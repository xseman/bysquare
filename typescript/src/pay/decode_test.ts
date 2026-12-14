/**
 * Tests for the decode module.
 *
 * Covers:
 * - Basic decoding of encoded QR strings
 * - Deserialization from tab-separated format
 * - Round-trip encode/decode verification
 * - Error handling for invalid inputs
 * - Property-based tests for decoding consistency
 */

import {
	describe,
	expect,
	test,
} from "bun:test";

import { decompress } from "lzma1";
import * as base32hex from "../base32hex.js";
import {
	crc32,
	crc32Bytes,
} from "../crc32.js";
import {
	buildBysquareHeader,
	buildPayloadLength,
	DecodeError,
	DecodeErrorMessage,
} from "../header.js";
import { FORSYS_INVOICE_ENCODED } from "../invoice/testdata/invoices.js";
import * as lzma from "../lzma.js";
import {
	decode,
	deserialize,
} from "./decode.js";
import { encode } from "./encode.js";
import {
	buildDataModel,
	buildPaymentOrder,
	DECODE_TEST_CASES,
	DIRECT_DEBIT_DATA,
	DIRECT_DEBIT_FIXTURE,
	DIRECT_DEBIT_SERIALIZED,
	MINIMAL_PAYMENT,
	PAYMENT_ORDER_FIXTURE,
	PAYMENT_ORDER_SERIALIZED,
	PAYMENT_ORDER_WITH_DIACRITICS_FIXTURE,
	ROUND_TRIP_TEST_CASES,
	SERIALIZED_DATA_MISSING_IBAN,
	STANDING_ORDER_DATA,
	STANDING_ORDER_FIXTURE,
	STANDING_ORDER_SERIALIZED,
	TEST_IBANS,
	VALID_PAYMENT_ORDER,
} from "./testdata/index.js";
import {
	DirectDebitScheme,
	DirectDebitType,
} from "./types.js";

describe("decode basic functionality", () => {
	test("decodes valid payment order", () => {
		const encoded = encode(VALID_PAYMENT_ORDER);
		const result = decode(encoded);

		expect(result).toBeDefined();
		expect(result.payments).toBeDefined();
		expect(result.payments.length).toBe(1);
	});

	test("decodes minimal payment", () => {
		const encoded = encode(MINIMAL_PAYMENT);
		const result = decode(encoded);

		expect(result).toBeDefined();
		expect(result.payments).toBeDefined();
		expect(result.payments.length).toBe(1);
	});

	test("decodes payment with diacritics", () => {
		const encoded = encode(PAYMENT_ORDER_WITH_DIACRITICS_FIXTURE);
		const result = decode(encoded);

		expect(result).toBeDefined();
		expect(result.payments).toBeDefined();
		expect(result.payments.length).toBe(1);
	});

	test("decodes standing order", () => {
		const encoded = encode(STANDING_ORDER_DATA);
		const result = decode(encoded);

		expect(result).toBeDefined();
		expect(result.payments).toBeDefined();
		expect(result.payments.length).toBe(1);
	});

	test("decodes direct debit", () => {
		const encoded = encode(DIRECT_DEBIT_DATA);
		const result = decode(encoded);

		expect(result).toBeDefined();
		expect(result.payments).toBeDefined();
		expect(result.payments.length).toBe(1);
	});

	test("decodes a lowercase QR string", () => {
		const encoded = encode(VALID_PAYMENT_ORDER, { deburr: false });

		const result = decode(encoded.toLowerCase());

		expect(result).toEqual(VALID_PAYMENT_ORDER);
	});

	test("decodes a padded QR string", () => {
		const encoded = encode(VALID_PAYMENT_ORDER, { deburr: false });
		const padded = encoded.padEnd(Math.ceil(encoded.length / 8) * 8, "=");

		const result = decode(padded);

		expect(result).toEqual(VALID_PAYMENT_ORDER);
	});
});

describe("decode error cases", () => {
	test("empty string throws error", () => {
		expect(() => decode("")).toThrow();
	});

	test("invalid base32hex characters throw error", () => {
		expect(() => decode("INVALID123XYZ")).toThrow();
	});

	test("malformed BySquare data throws error", () => {
		expect(() => decode("91JPRV3F41BPYWKCCGGG")).toThrow();
	});

	test("too short data throws error", () => {
		expect(() => decode("00")).toThrow();
	});

	test("data with invalid header throws error", () => {
		expect(() => decode("FF00")).toThrow();
	});

	test("throws for invalid input", () => {
		expect(() => decode("0804!")).toThrow("Invalid base32hex string");
	});

	test("throws DecodeError for an Invoice by square string", () => {
		expect(() => decode(FORSYS_INVOICE_ENCODED)).toThrow("Expected bysquareType 0 (PAY), got 1");
	});

	test("throws UnsupportedVersion for version > 1.2.0", () => {
		const fakeHeader = new Uint8Array([0x03, 0x00, 0x00, 0x00]);
		const encoded = base32hex.encode(fakeHeader, false);

		expect(() => decode(encoded)).toThrow(DecodeErrorMessage.UnsupportedVersion);
	});

	test("round-trips a payload starting with a UTF-8 BOM", () => {
		const data = buildDataModel({
			invoiceId: "\uFEFFINV-BOM",
			payments: [buildPaymentOrder()],
		});

		const decoded = decode(encode(data));

		expect(decoded.invoiceId).toBe("\uFEFFINV-BOM");
	});

	test("checks the CRC32 over raw bytes, so invalid UTF-8 decodes as in Go", () => {
		const body = new Uint8Array([0x69, 0x64, 0xFF, 0x09, 0x30]); // "id\xFF\t0"
		const payload = new Uint8Array(4 + body.byteLength);
		new DataView(payload.buffer).setUint32(0, crc32Bytes(body), true);
		payload.set(body, 4);
		const header = buildBysquareHeader([0x00, 0x02, 0x00, 0x00]);
		const payloadLength = buildPayloadLength(payload.byteLength);
		const compressed = lzma.compress(payload);
		const qr = base32hex.encode([...header, ...payloadLength, ...compressed], false);

		const decoded = decode(qr);

		expect(decoded.invoiceId).toBe("id\uFFFD");
	});

	test("throws DecodeError when the payload length header is zero", () => {
		const bytes = base32hex.decode(encode(structuredClone(VALID_PAYMENT_ORDER)));
		bytes[2] = 0x00;
		bytes[3] = 0x00;

		expect(() => decode(base32hex.encode(bytes, false))).toThrow(
			DecodeErrorMessage.LZMADecompressionFailed,
		);
	});

	test("throws DecodeError when the payload length header is shorter than the checksum", () => {
		const bytes = base32hex.decode(encode(structuredClone(VALID_PAYMENT_ORDER)));
		bytes[2] = 0x02;
		bytes[3] = 0x00;

		expect(() => decode(base32hex.encode(bytes, false))).toThrow(
			DecodeErrorMessage.LZMADecompressionFailed,
		);
	});

	test("throws DecodeError when the payload length header truncates the payload", () => {
		const bytes = base32hex.decode(encode(structuredClone(VALID_PAYMENT_ORDER)));
		bytes[2] = 0x10;
		bytes[3] = 0x00;

		expect(() => decode(base32hex.encode(bytes, false))).toThrow(DecodeError);
	});

	test("decodes when the payload length header exceeds the real payload", () => {
		const bytes = base32hex.decode(encode(structuredClone(VALID_PAYMENT_ORDER)));
		bytes[2] = 0xFF;
		bytes[3] = 0xFF;

		const result = decode(base32hex.encode(bytes, false));

		expect(result.payments[0].bankAccounts[0].iban).toBe(TEST_IBANS.SK_VALID);
	});
});

describe("decode deserialization", () => {
	test("throws missing IBAN error", () => {
		const serialized = SERIALIZED_DATA_MISSING_IBAN;

		expect(() => deserialize(serialized)).toThrow(
			new DecodeError(DecodeErrorMessage.MissingIBAN),
		);
	});

	test("caps the payment count at the fields available", () => {
		const result = deserialize("\t99999999");

		expect(result.payments.length).toBeLessThanOrEqual(2);
	});

	test("treats fractional counts as zero", () => {
		const result = deserialize("\t1.5\t");

		expect(result.payments).toEqual([]);
	});

	test("rejects input shorter than header and payload length", () => {
		expect(() => decode("0000")).toThrow("LZMA decompression failed");
	});

	test("deserializes payment order", () => {
		const result = deserialize(PAYMENT_ORDER_SERIALIZED);
		expect(result).toEqual(PAYMENT_ORDER_FIXTURE);
	});

	test("deserializes standing order", () => {
		const result = deserialize(STANDING_ORDER_SERIALIZED);
		expect(result).toEqual(STANDING_ORDER_FIXTURE);
	});

	test("deserializes direct debit", () => {
		const result = deserialize(DIRECT_DEBIT_SERIALIZED);
		expect(result).toEqual(DIRECT_DEBIT_FIXTURE);
	});

	test("validates CRC32 checksum on decode", () => {
		const encoded = encode(MINIMAL_PAYMENT);

		const decoded_base32 = base32hex.decode(encoded, true);
		const compressed = decoded_base32.slice(4);

		const lzmaHeader = new Uint8Array(13);
		lzmaHeader[0] = 0x5d;
		lzmaHeader[1] = 0x00;
		lzmaHeader[2] = 0x00;
		lzmaHeader[3] = 0x02;
		lzmaHeader[4] = 0x00;

		const payloadLength = decoded_base32[2] | (decoded_base32[3] << 8);
		lzmaHeader[5] = payloadLength & 0xFF;
		lzmaHeader[6] = (payloadLength >> 8) & 0xFF;

		const lzmaFull = new Uint8Array([...lzmaHeader, ...compressed]);
		const decompressed = decompress(lzmaFull);

		const checksum = decompressed!.slice(0, 4);
		const body = decompressed!.slice(4);
		const bodyText = new TextDecoder("utf-8").decode(body);

		const checksumValue = new DataView(
			checksum.buffer,
			checksum.byteOffset,
			4,
		).getUint32(0, true);
		const expectedChecksum = crc32(bodyText);

		expect(checksumValue).toBe(expectedChecksum);
	});
});

describe("decode multiple data", () => {
	test("decodes various QR codes correctly", () => {
		for (const [qr, encoded] of DECODE_TEST_CASES) {
			const decoded = decode(qr);
			expect(decoded).toEqual(encoded);
		}
	});
});

describe("decode property based", () => {
	test("decode always returns valid DataModel for encoded data", () => {
		const validIbans = [
			TEST_IBANS.SK_VALID,
			TEST_IBANS.CZ_VALID,
			TEST_IBANS.AT_VALID,
		];

		for (let i = 0; i < 50; i++) {
			const randomData = buildDataModel({
				invoiceId: `test-${i}`,
				payments: [buildPaymentOrder({
					amount: Math.round(Math.random() * 10_000) / 100,
					bankAccounts: [{
						iban: validIbans[Math.floor(Math.random() * validIbans.length)],
					}],
					variableSymbol: String(Math.floor(Math.random() * 999_999)),
				})],
			});

			const encoded = encode(randomData);
			const decoded = decode(encoded);

			expect(decoded).toEqual(randomData);
		}
	});
});

describe("decode amount", () => {
	test("decodes a missing amount as undefined", () => {
		const data = buildDataModel({
			payments: [buildPaymentOrder({ amount: undefined })],
		});

		const decoded = decode(encode(data));

		expect(decoded.payments[0].amount).toBeUndefined();
	});

	test("decodes a zero amount as missing, as Go writes it", () => {
		const data = buildDataModel({
			payments: [buildPaymentOrder({ amount: 0 })],
		});

		const decoded = decode(encode(data));

		expect(decoded.payments[0].amount).toBeUndefined();
	});
});

describe("round trip verification", () => {
	test.each(ROUND_TRIP_TEST_CASES as unknown as any[])("$name", ({ data }) => {
		const encoded = encode(data, { deburr: false });
		const decoded = decode(encoded);
		expect(decoded).toEqual(data);
	});
});

describe("decode field consumption alignment", () => {
	test("standing order fields consumed even when type does not match", () => {
		const serialized = [
			"", // invoiceId
			"1", // paymentsCount
			"1", // type: PaymentOrder
			"100", // amount
			"EUR", // currencyCode
			"", // paymentDueDate
			"", // variableSymbol
			"", // constantSymbol
			"", // specificSymbol
			"", // originatorsReferenceInformation
			"", // paymentNote
			"1", // bankAccountsCount
			"SK9611000000002918599669", // iban
			"", // bic
			"1", // standingOrderExt flag
			"15", // day (should be consumed)
			"1", // month (should be consumed)
			"m", // periodicity (should be consumed)
			"", // lastDate (should be consumed)
			"0", // directDebitExt flag
			"Test Beneficiary", // beneficiaryName
			"", // beneficiaryStreet
			"", // beneficiaryCity
		].join("\t");

		const result = deserialize(serialized);

		expect(result.payments[0].type).toBe(1);
		expect(result.payments[0].beneficiary.name).toBe("Test Beneficiary");
	});

	test("direct debit fields consumed even when type does not match", () => {
		const serialized = [
			"", // invoiceId
			"1", // paymentsCount
			"1", // type: PaymentOrder
			"100", // amount
			"EUR", // currencyCode
			"", // paymentDueDate
			"", // variableSymbol
			"", // constantSymbol
			"", // specificSymbol
			"", // originatorsReferenceInformation
			"", // paymentNote
			"1", // bankAccountsCount
			"SK9611000000002918599669", // iban
			"", // bic
			"0", // standingOrderExt flag
			"1", // directDebitExt flag
			"0", // directDebitScheme (should be consumed)
			"0", // directDebitType (should be consumed)
			"", // variableSymbol (should be consumed)
			"", // specificSymbol (should be consumed)
			"", // originatorsReferenceInformation (should be consumed)
			"", // mandateId (should be consumed)
			"", // creditorId (should be consumed)
			"", // contractId (should be consumed)
			"", // maxAmount (should be consumed)
			"", // validTillDate (should be consumed)
			"Test Beneficiary", // beneficiaryName
			"", // beneficiaryStreet
			"", // beneficiaryCity
		].join("\t");

		const result = deserialize(serialized);

		expect(result.payments[0].type).toBe(1);
		expect(result.payments[0].beneficiary.name).toBe("Test Beneficiary");
	});

	test("round-trips combined payment options (PaymentOrder | StandingOrder)", () => {
		const data = buildDataModel({
			payments: [{
				type: 3,
				amount: 50,
				currencyCode: "EUR",
				bankAccounts: [{ iban: TEST_IBANS.SK_VALID }],
				beneficiary: { name: "Test" },
				day: 15,
				month: 1,
				periodicity: "m",
				lastDate: "20261231",
			}],
		});

		const decoded = decode(encode(data));

		expect(decoded.payments[0]).toMatchObject({
			type: 3,
			day: 15,
			month: 1,
			periodicity: "m",
			lastDate: "20261231",
		});
	});

	test("round-trips combined payment options (PaymentOrder | DirectDebit)", () => {
		const data = buildDataModel({
			payments: [{
				type: 5,
				amount: 75,
				currencyCode: "EUR",
				bankAccounts: [{ iban: TEST_IBANS.SK_VALID }],
				beneficiary: { name: "Test" },
				directDebitScheme: DirectDebitScheme.Sepa,
				directDebitType: DirectDebitType.Recurrent,
				mandateId: "MANDATE-1",
				creditorId: "CRED-1",
				maxAmount: 100,
				validTillDate: "20261231",
			}],
		});

		const decoded = decode(encode(data));

		expect(decoded.payments[0]).toMatchObject({
			type: 5,
			directDebitScheme: DirectDebitScheme.Sepa,
			directDebitType: DirectDebitType.Recurrent,
			mandateId: "MANDATE-1",
			creditorId: "CRED-1",
			maxAmount: 100,
			validTillDate: "20261231",
		});
	});

	test("decodes missing currencyCode on truncated payload as empty string", () => {
		const result = deserialize("\t1\t1");

		expect(result.payments[0].currencyCode).toBe("");
	});
});
