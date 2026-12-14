import * as base32hex from "../base32hex.js";
import { crc32Bytes } from "../crc32.js";
import {
	decodeCount,
	decodeNumber,
	decodeString,
} from "../field.js";
import {
	DecodeError,
	DecodeErrorMessage,
	decodeHeader,
} from "../header.js";
import * as lzma from "../lzma.js";
import { Version } from "../types.js";
import type {
	Contact,
	CustomerParty,
	DataModel,
	InvoiceDocumentType,
	MonetarySummary,
	PostalAddress,
	SingleInvoiceLine,
	SupplierParty,
	TaxCategorySummary,
} from "./types.js";

const textDecoder = new TextDecoder("utf-8", { ignoreBOM: true });

/**
 * Parse a tab-separated intermediate format into DataModel.
 *
 * Field order follows the specification (40 + N×5 fields).
 */
export function deserialize(
	tabString: string,
	documentType: InvoiceDocumentType,
): DataModel {
	const data = tabString.split("\t");
	let i = 0;

	function next(): string | undefined {
		return data[i++];
	}

	// Core fields (9)
	const invoiceId = next() ?? "";
	const issueDate = next() ?? "";
	const taxPointDate = decodeString(next());
	const orderId = decodeString(next());
	const deliveryNoteId = decodeString(next());
	const localCurrencyCode = next() ?? "";
	const foreignCurrencyCode = decodeString(next());
	const currRate = decodeNumber(next());
	const referenceCurrRate = decodeNumber(next());

	// Supplier party (13 fields)
	const supplierPartyName = next() ?? "";
	const supplierCompanyTaxId = decodeString(next());
	const supplierCompanyVatId = decodeString(next());
	const supplierCompanyRegisterId = decodeString(next());

	const postalAddress: PostalAddress = {
		streetName: decodeString(next()),
		buildingNumber: decodeString(next()),
		cityName: decodeString(next()),
		postalZone: decodeString(next()),
		state: decodeString(next()),
		country: decodeString(next()),
	};

	const contactName = decodeString(next());
	const contactTelephone = decodeString(next());
	const contactEmail = decodeString(next());
	const contact: Contact | undefined = (contactName || contactTelephone || contactEmail)
		? {
			name: contactName,
			telephone: contactTelephone,
			email: contactEmail,
		}
		: undefined;

	const supplierParty: SupplierParty = {
		partyName: supplierPartyName,
		companyTaxId: supplierCompanyTaxId,
		companyVatId: supplierCompanyVatId,
		companyRegisterId: supplierCompanyRegisterId,
		postalAddress,
		contact,
	};

	// Customer party (5 fields)
	const customerPartyName = next() ?? "";
	const customerCompanyTaxId = decodeString(next());
	const customerCompanyVatId = decodeString(next());
	const customerCompanyRegisterId = decodeString(next());
	const partyIdentification = decodeString(next());

	const customerParty: CustomerParty = {
		partyName: customerPartyName,
		companyTaxId: customerCompanyTaxId,
		companyVatId: customerCompanyVatId,
		companyRegisterId: customerCompanyRegisterId,
		partyIdentification,
	};

	// Invoice detail
	const numberOfInvoiceLines = decodeNumber(next());
	const invoiceDescription = decodeString(next());

	// Single invoice line (7 fields)
	const lineOrderId = decodeString(next());
	const lineDeliveryNoteId = decodeString(next());
	const lineItemName = decodeString(next());
	const lineItemEanCode = decodeString(next());
	const linePeriodFrom = decodeString(next());
	const linePeriodTo = decodeString(next());
	const lineQuantity = decodeNumber(next());

	const hasSingleLine = lineOrderId !== undefined
		|| lineDeliveryNoteId !== undefined
		|| lineItemName !== undefined
		|| lineItemEanCode !== undefined
		|| linePeriodFrom !== undefined
		|| linePeriodTo !== undefined
		|| lineQuantity !== undefined;

	const singleInvoiceLine: SingleInvoiceLine | undefined = hasSingleLine
		? {
			orderLineId: lineOrderId,
			deliveryNoteLineId: lineDeliveryNoteId,
			itemName: lineItemName,
			itemEanCode: lineItemEanCode,
			periodFromDate: linePeriodFrom,
			periodToDate: linePeriodTo,
			invoicedQuantity: lineQuantity,
		}
		: undefined;

	// Tax category summaries (5 fields per summary)
	const rawTaxCount = next();
	const remaining = Math.max(data.length - i, 0);
	const taxCount = decodeCount(rawTaxCount, Math.floor(remaining / 5));
	const taxCategorySummaries: TaxCategorySummary[] = [];

	for (let t = 0; t < taxCount; t++) {
		taxCategorySummaries.push({
			classifiedTaxCategory: Number(next() ?? "0"),
			taxExclusiveAmount: Number(next() ?? "0"),
			taxAmount: Number(next() ?? "0"),
			alreadyClaimedTaxExclusiveAmount: decodeNumber(next()),
			alreadyClaimedTaxAmount: decodeNumber(next()),
		});
	}

	// Monetary summary (2 fields)
	const monetarySummary: MonetarySummary = {
		payableRoundingAmount: decodeNumber(next()),
		paidDepositsAmount: decodeNumber(next()),
	};

	// Payment means bitmask
	const paymentMeans = decodeNumber(next());

	return {
		documentType,
		invoiceId,
		issueDate,
		taxPointDate,
		orderId,
		deliveryNoteId,
		localCurrencyCode,
		foreignCurrencyCode,
		currRate,
		referenceCurrRate,
		supplierParty,
		customerParty,
		numberOfInvoiceLines,
		invoiceDescription,
		singleInvoiceLine,
		taxCategorySummaries,
		monetarySummary,
		paymentMeans,
	};
}

/**
 * Decode QR string into DataModel.
 *
 * Expects bysquareType=1 in the header. The documentType nibble determines the
 * specific invoice subtype (Invoice, ProformaInvoice, CreditNote, DebitNote,
 * AdvanceInvoice).
 *
 * @see 3.16.
 * @param qr base32hex encoded bysquare binary data
 */
export function decode(qr: string): DataModel {
	// Loose, as in the Go implementation: a scanner or a user may hand the
	// string over in lower case.
	const bytes = base32hex.decode(qr, true);

	if (bytes.byteLength < 4) {
		throw new DecodeError(DecodeErrorMessage.LZMADecompressionFailed, {
			error: "Input is shorter than the header and payload length",
		});
	}

	const headerBytes = bytes.subarray(0, 2);
	const headerData = decodeHeader(headerBytes);

	if (headerData.bysquareType !== 0x01) {
		throw new DecodeError("Expected bysquareType 1 (Invoice), got " + headerData.bysquareType, {
			bysquareType: headerData.bysquareType,
		});
	}

	if (headerData.version > Version["1.2.0"]) {
		throw new DecodeError(DecodeErrorMessage.UnsupportedVersion, {
			version: headerData.version,
		});
	}

	const payloadLength = bytes[2] | (bytes[3] << 8);
	if (payloadLength < 4) {
		throw new DecodeError(DecodeErrorMessage.LZMADecompressionFailed, {
			error: "Decompressed payload is shorter than the CRC32 checksum",
		});
	}

	const decompressed = lzma.decompress(bytes.subarray(4), payloadLength);

	if (decompressed.byteLength < 4) {
		throw new DecodeError(DecodeErrorMessage.LZMADecompressionFailed, {
			error: "Decompressed payload is shorter than the CRC32 checksum",
		});
	}

	// Verify CRC32 checksum on raw decompressed bytes before UTF-8 decoding
	const storedChecksum = new DataView(decompressed.buffer, decompressed.byteOffset, 4)
		.getUint32(0, true);
	const decompressedBody = decompressed.subarray(4);

	const computedChecksum = crc32Bytes(decompressedBody);

	if (storedChecksum !== computedChecksum) {
		throw new DecodeError("CRC32 checksum mismatch", {
			stored: storedChecksum,
			computed: computedChecksum,
		});
	}

	const decoded = textDecoder.decode(decompressedBody);

	return deserialize(decoded, headerData.documentType as InvoiceDocumentType);
}
