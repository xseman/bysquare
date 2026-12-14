import * as base32hex from "../base32hex.js";
import { deburr } from "../deburr.js";
import {
	formatAccountCode,
	formatDecimal,
	sanitize,
} from "../field.js";
import {
	addChecksum,
	buildBysquareHeader,
	buildPayloadLength,
} from "../header.js";
import * as lzma from "../lzma.js";
import { Version } from "../types.js";
import {
	DataModel,
	type DirectDebit,
	DirectDebitScheme,
	DirectDebitType,
	Month,
	type Payment,
	PaymentOptions,
	Periodicity,
	type StandingOrder,
} from "./types.js";
import { validateDataModel } from "./validations.js";

function hasStandingOrder(
	payment: Payment,
): payment is Extract<Payment, { periodicity: StandingOrder["periodicity"]; }> {
	return (payment.type & PaymentOptions.StandingOrder) !== 0;
}

function hasDirectDebit(
	payment: Payment,
): payment is Extract<Payment, { directDebitScheme?: DirectDebit["directDebitScheme"]; }> {
	return (payment.type & PaymentOptions.DirectDebit) !== 0;
}

function resolveEnumNumber<T extends Record<string, number>>(
	map: T,
	value: keyof T | number | undefined,
): string | undefined {
	if (typeof value === "string") {
		return Object.hasOwn(map, value)
			? map[value as keyof T].toString()
			: undefined;
	}

	return value?.toString();
}

function resolvePeriodicity(value: keyof typeof Periodicity | string): string | undefined {
	const resolved = Object.hasOwn(Periodicity, value)
		? Periodicity[value as keyof typeof Periodicity]
		: value;

	return sanitize(resolved);
}

/**
 * Transform DataModel to a tab-separated intermediate format.
 *
 * Base fields
 * - Field 0: invoiceId
 * - Field 1: paymentsCount
 *
 * Payment block (repeated `paymentsCount` times)
 * - Field +0: type
 * - Field +1: amount
 * - Field +2: currencyCode
 * - Field +3: paymentDueDate (YYYYMMDD)
 * - Field +4: variableSymbol
 * - Field +5: constantSymbol
 * - Field +6: specificSymbol
 * - Field +7: originatorsReferenceInformation
 * - Field +8: paymentNote
 * - Field +9: bankAccountsCount
 *
 * Bank account block (nested, repeated `bankAccountsCount` times)
 * - Field +0: iban
 * - Field +1: bic
 *
 * Standing order extension
 * - Field +X: standingOrderExt ("0" | "1")
 *   - if "1":
 *     - Field +1: day
 *     - Field +2: month (classifier sum)
 *     - Field +3: periodicity
 *     - Field +4: lastDate (YYYYMMDD)
 *
 * Direct debit extension
 * - Field +Y: directDebitExt ("0" | "1")
 *   - if "1":
 *     - Field +1: directDebitScheme
 *     - Field +2: directDebitType
 *     - Field +3: variableSymbol
 *     - Field +4: specificSymbol
 *     - Field +5: originatorsReferenceInformation
 *     - Field +6: mandateId
 *     - Field +7: creditorId
 *     - Field +8: contractId
 *     - Field +9: maxAmount
 *     - Field +10: validTillDate
 *
 * Beneficiary block (repeated per payment)
 * - Field +0: beneficiaryName
 * - Field +1: beneficiaryStreet
 * - Field +2: beneficiaryCity
 *
 * @see Table 15
 */
export function serialize(data: DataModel): string {
	const s = new Array<string | undefined>();

	// Base fields
	s.push(sanitize(data.invoiceId?.toString()));
	s.push(data.payments.length.toString());

	for (const p of data.payments) {
		// Payment fields
		s.push(p.type.toString());
		s.push(formatDecimal(p.amount));
		s.push(sanitize(p.currencyCode));
		s.push(sanitize(p.paymentDueDate));
		s.push(sanitize(p.variableSymbol));
		s.push(sanitize(p.constantSymbol));
		s.push(sanitize(p.specificSymbol));
		s.push(sanitize(p.originatorsReferenceInformation));
		s.push(sanitize(p.paymentNote));

		// Bank accounts
		s.push(p.bankAccounts.length.toString());
		for (const ba of p.bankAccounts) {
			s.push(formatAccountCode(ba.iban));
			s.push(formatAccountCode(ba.bic));
		}

		// Standing order extension
		if (hasStandingOrder(p)) {
			s.push("1");
			s.push(p.day ? p.day.toString() : undefined);
			s.push(p.month ? resolveEnumNumber(Month, p.month) : undefined);
			s.push(resolvePeriodicity(p.periodicity));
			s.push(sanitize(p.lastDate));
		} else {
			s.push("0");
		}

		// Direct debit extension
		if (hasDirectDebit(p)) {
			s.push("1");

			// The scheme and the type are required in a direct debit, and Go
			// cannot leave them out, so a missing one is written as 0, Other
			// and OneOff.
			const scheme = p.directDebitScheme ?? DirectDebitScheme.Other;
			const type = p.directDebitType ?? DirectDebitType.OneOff;
			s.push(resolveEnumNumber(DirectDebitScheme, scheme));
			s.push(resolveEnumNumber(DirectDebitType, type));

			s.push(sanitize(p.ddVariableSymbol?.toString()));
			s.push(sanitize(p.ddSpecificSymbol?.toString()));
			s.push(sanitize(p.ddOriginatorsReferenceInformation?.toString()));
			s.push(sanitize(p.mandateId?.toString()));
			s.push(sanitize(p.creditorId?.toString()));
			s.push(sanitize(p.contractId?.toString()));
			s.push(formatDecimal(p.maxAmount));
			s.push(sanitize(p.validTillDate?.toString()));
		} else {
			s.push("0");
		}
	}

	// Beneficiary block (after all payments)
	for (const p of data.payments) {
		s.push(sanitize(p.beneficiary?.name));
		s.push(sanitize(p.beneficiary?.street));
		s.push(sanitize(p.beneficiary?.city));
	}

	return s.join("\t");
}

export function removeDiacritics(model: DataModel): void {
	for (const payment of model.payments) {
		if (payment.paymentNote) {
			payment.paymentNote = deburr(payment.paymentNote);
		}

		if (payment.beneficiary?.name) {
			payment.beneficiary.name = deburr(payment.beneficiary.name);
		}

		if (payment.beneficiary?.city) {
			payment.beneficiary.city = deburr(payment.beneficiary.city);
		}

		if (payment.beneficiary?.street) {
			payment.beneficiary.street = deburr(payment.beneficiary.street);
		}
	}
}

export type EncodeOptions = {
	/**
	 * Many banking apps do not support diacritics, which results in errors when
	 * serializing data from QR codes.
	 *
	 * @default true
	 */
	deburr?: boolean;

	/**
	 * If true, validates the data model before encoding it.
	 *
	 * @default true
	 */
	validate?: boolean;

	/**
	 * Version of the BySquare format to use.
	 *
	 * Note: Version 1.2.0 requires beneficiary name. Earlier versions (1.0.0, 1.1.0)
	 * do not require it but may have limited banking app support for beneficiary fields.
	 *
	 * @default Version["1.2.0"]
	 */
	version?: Version;
};

/**
 * Generate QR string ready for encoding into text QR code.
 *
 * Complete BySquare QR binary structure:
 * ```
 * +------------------+------------------+-----------------------------+
 * |     2 bytes      |     2 bytes      |          Variable           |
 * +------------------+------------------+-----------------------------+
 * | Bysquare Header  | Payload Length   |         LZMA Body           |
 * | (4 nibbles)      | (little-endian)  |  (compressed CRC+payload)   |
 * +------------------+------------------+-----------------------------+
 *         |                  |                       |
 *         v                  v                       v
 * +-----+-----+-----+-----+  +-----+-----+  +---------+-----------+
 * | 4b  | 4b  | 4b  | 4b  |  | LSB | MSB |  | Header  | Body      |
 * +-----+-----+-----+-----+  +-----+-----+  | (13B)   | (var)     |
 * | Type| Ver | Doc |Resv |  |   Length  |  | omitted |           |
 * +-----+-----+-----+-----+  +-----------+  +---------+-----------+
 *                                                       |
 *                                                       v
 *                                           +--------+-------------+
 *                                           | CRC32  | Tab-sep     |
 *                                           | (4B)   | payload     |
 *                                           +--------+-------------+
 * ```
 *
 * @param model - Data model to encode
 * @param options - Options for encoding
 *
 * @default options.deburr - true
 * @default options.validate - true
 *
 * @see 3.16.
 */
export function encode(
	model: DataModel,
	options: EncodeOptions = {},
): string {
	// Each option falls back on its own, so passing only one of them keeps
	// the defaults of the others.
	const shouldDeburr = options.deburr ?? true;
	const shouldValidate = options.validate ?? true;
	const version = options.version ?? Version["1.2.0"];

	if (shouldDeburr) {
		// Deburr a copy, the caller's model keeps its diacritics.
		model = {
			...model,
			payments: model.payments.map((payment) => ({
				...payment,
				beneficiary: payment.beneficiary && { ...payment.beneficiary },
			})),
		};
		removeDiacritics(model);
	}

	if (shouldValidate) {
		validateDataModel(model, version);
	}

	const payloadTabbed = serialize(model);
	const payloadChecked = addChecksum(payloadTabbed);
	const lzmaBody = lzma.compress(payloadChecked);

	const header = buildBysquareHeader([0x00, version, 0x00, 0x00]);
	const payloadLength = buildPayloadLength(payloadChecked.byteLength);
	const output = new Uint8Array(header.length + payloadLength.byteLength + lzmaBody.byteLength);
	output.set(header, 0);
	output.set(payloadLength, header.length);
	output.set(lzmaBody, header.length + payloadLength.byteLength);

	return base32hex.encode(output, false);
}
