import * as base32hex from "../base32hex.js";
import {
	formatDecimal,
	formatDecimalRequired,
	sanitize,
} from "../field.js";
import {
	addChecksum,
	buildBysquareHeader,
	buildPayloadLength,
} from "../header.js";
import * as lzma from "../lzma.js";
import { Version } from "../types.js";
import type { DataModel } from "./types.js";
import { validateDataModel } from "./validations.js";

/**
 * Transform DataModel to a tab-separated intermediate format.
 *
 * Field order follows the specification (40 + N×5 fields):
 *
 * - Field 0: invoiceId
 * - Field 1: issueDate (YYYYMMDD)
 * - Field 2: taxPointDate (YYYYMMDD)
 * - Field 3: orderId
 * - Field 4: deliveryNoteId
 * - Field 5: localCurrencyCode
 * - Field 6: foreignCurrencyCode
 * - Field 7: currRate
 * - Field 8: referenceCurrRate
 *
 * Supplier party (13 fields):
 * - Fields 9-12: partyName, companyTaxId, companyVatId, companyRegisterId
 * - Fields 13-18: postalAddress (streetName, buildingNumber, cityName, postalZone, state, country)
 * - Fields 19-21: contact (name, telephone, email)
 *
 * Customer party (5 fields):
 * - Fields 22-25: partyName, companyTaxId, companyVatId, companyRegisterId
 * - Field 26: partyIdentification
 *
 * - Field 27: numberOfInvoiceLines
 * - Field 28: invoiceDescription
 *
 * Single invoice line (7 fields):
 * - Fields 29-35: orderLineId, deliveryNoteLineId, itemName, itemEanCode,
 *                 periodFromDate, periodToDate, invoicedQuantity
 *
 * Tax category summaries:
 * - Field 36: count
 * - Fields 37..36+N×5: per summary (classifiedTaxCategory, taxExclusiveAmount,
 *                      taxAmount, alreadyClaimedTaxExclusiveAmount, alreadyClaimedTaxAmount)
 *
 * Monetary summary (2 fields):
 * - payableRoundingAmount, paidDepositsAmount
 *
 * - Last field: paymentMeans (bitmask)
 */
export function serialize(data: DataModel): string {
	const s = new Array<string | undefined>();

	// Core fields
	s.push(sanitize(data.invoiceId));
	s.push(sanitize(data.issueDate));
	s.push(sanitize(data.taxPointDate));
	s.push(sanitize(data.orderId));
	s.push(sanitize(data.deliveryNoteId));
	s.push(sanitize(data.localCurrencyCode));
	s.push(sanitize(data.foreignCurrencyCode));
	s.push(formatDecimal(data.currRate));
	s.push(formatDecimal(data.referenceCurrRate));

	// Supplier party (13 fields)
	const sp = data.supplierParty;
	s.push(sanitize(sp.partyName));
	s.push(sanitize(sp.companyTaxId));
	s.push(sanitize(sp.companyVatId));
	s.push(sanitize(sp.companyRegisterId));

	const pa = sp.postalAddress;
	s.push(sanitize(pa.streetName));
	s.push(sanitize(pa.buildingNumber));
	s.push(sanitize(pa.cityName));
	s.push(sanitize(pa.postalZone));
	s.push(sanitize(pa.state));
	s.push(sanitize(pa.country));

	const contact = sp.contact;
	s.push(sanitize(contact?.name));
	s.push(sanitize(contact?.telephone));
	s.push(sanitize(contact?.email));

	// Customer party (5 fields)
	const cp = data.customerParty;
	s.push(sanitize(cp.partyName));
	s.push(sanitize(cp.companyTaxId));
	s.push(sanitize(cp.companyVatId));
	s.push(sanitize(cp.companyRegisterId));
	s.push(sanitize(cp.partyIdentification));

	// Invoice detail
	s.push(data.numberOfInvoiceLines?.toString());
	s.push(sanitize(data.invoiceDescription));

	// Single invoice line (7 fields)
	const line = data.singleInvoiceLine;
	s.push(sanitize(line?.orderLineId));
	s.push(sanitize(line?.deliveryNoteLineId));
	s.push(sanitize(line?.itemName));
	s.push(sanitize(line?.itemEanCode));
	s.push(sanitize(line?.periodFromDate));
	s.push(sanitize(line?.periodToDate));
	s.push(line ? formatDecimalRequired(line.invoicedQuantity ?? 0) : undefined);

	// Tax category summaries
	s.push(data.taxCategorySummaries.length.toString());
	// The amounts are always written as a number, 0 when unset, as the
	// official by square library reads an empty amount as 0 and writes it
	// back as "0".
	for (const tcs of data.taxCategorySummaries) {
		s.push(formatDecimalRequired(tcs.classifiedTaxCategory));
		s.push(formatDecimalRequired(tcs.taxExclusiveAmount ?? 0));
		s.push(formatDecimalRequired(tcs.taxAmount ?? 0));
		s.push(formatDecimalRequired(tcs.alreadyClaimedTaxExclusiveAmount ?? 0));
		s.push(formatDecimalRequired(tcs.alreadyClaimedTaxAmount ?? 0));
	}

	// Monetary summary (2 fields), written as a number like the amounts above
	s.push(formatDecimalRequired(data.monetarySummary.payableRoundingAmount ?? 0));
	s.push(formatDecimalRequired(data.monetarySummary.paidDepositsAmount ?? 0));

	// Payment means bitmask
	s.push(data.paymentMeans ? data.paymentMeans.toString() : undefined);

	return s.join("\t");
}

export type EncodeOptions = {
	/**
	 * Validate the data model before encoding.
	 *
	 * @default true
	 */
	validate?: boolean;

	/**
	 * Version of the BySquare format to use.
	 *
	 * The official app only recognizes headers with version=0 and performs
	 * strict equality matching, so version 1.0.0 is the only compatible
	 * value.
	 *
	 * @default Version["1.0.0"]
	 */
	version?: Version;
};

/**
 * Encode an invoice data model into a QR string.
 *
 * Uses bysquareType=1 and the documentType from DataModel to build
 * the header. The binary pipeline is shared with PAY by square:
 * serialize → CRC32 → LZMA → header + length → base32hex.
 *
 * @see 3.16.
 */
export function encode(
	model: DataModel,
	options: EncodeOptions = {},
): string {
	// Each option falls back on its own, so passing only the version keeps
	// validation on.
	const shouldValidate = options.validate ?? true;
	const version = options.version ?? Version["1.0.0"];

	if (shouldValidate) {
		validateDataModel(model);
	}

	const payloadTabbed = serialize(model);
	const payloadChecked = addChecksum(payloadTabbed);

	const bysquareType = 0x01; // TYPE_INVOICE
	const header = buildBysquareHeader([bysquareType, version, model.documentType, 0x00]);
	const payloadLength = buildPayloadLength(payloadChecked.byteLength);
	const lzmaBody = lzma.compress(payloadChecked);
	const output = new Uint8Array(header.length + payloadLength.byteLength + lzmaBody.byteLength);
	output.set(header, 0);
	output.set(payloadLength, header.length);
	output.set(lzmaBody, header.length + payloadLength.byteLength);

	return base32hex.encode(output, false);
}
