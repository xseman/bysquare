/**
 * Tests for the encode module.
 *
 * Covers:
 * - Basic encoding of payment orders, standing orders, and direct debits
 * - Serialization to tab-separated format
 * - Diacritics removal (deburr)
 * - Error handling for invalid inputs
 * - Property-based tests for encoding consistency
 */

import {
	describe,
	expect,
	test,
} from "bun:test";

import * as base32hex from "../base32hex.js";
import { addChecksum } from "../header.js";
import { Version } from "../types.js";
import { decode } from "./decode.js";
import {
	encode,
	removeDiacritics,
	serialize,
} from "./encode.js";
import {
	buildDataModel,
	buildPaymentOrder,
	DIRECT_DEBIT_DATA,
	DIRECT_DEBIT_FIXTURE,
	DIRECT_DEBIT_SERIALIZED,
	MINIMAL_PAYMENT,
	PAYMENT_ORDER_FIXTURE,
	PAYMENT_ORDER_SERIALIZED,
	PAYMENT_ORDER_WITH_DIACRITICS_FIXTURE,
	PAYMENT_ORDER_WITHOUT_DIACRITICS_EXPECTED,
	STANDING_ORDER_DATA,
	STANDING_ORDER_FIXTURE,
	STANDING_ORDER_SERIALIZED,
	TEST_IBANS,
	VALID_PAYMENT_ORDER,
	WIRE_FORMAT_TEST_CASES,
} from "./testdata/index.js";
import {
	CurrencyCode,
	type DirectDebit,
	DirectDebitScheme,
	DirectDebitType,
	Month,
	PaymentOptions,
	Periodicity,
	type StandingOrder,
} from "./types.js";

describe("encode basic functionality", () => {
	test("encodes valid payment order", () => {
		const result = encode(VALID_PAYMENT_ORDER);

		expect(result).toBeDefined();
		expect(typeof result).toBe("string");
		expect(result.length).toBeGreaterThan(0);
		expect(result.startsWith("08")).toBe(true);
	});

	test("encodes minimal payment", () => {
		const result = encode(MINIMAL_PAYMENT);

		expect(result).toBeDefined();
		expect(typeof result).toBe("string");
		expect(result.length).toBeGreaterThan(0);
	});

	test("encodes standing order", () => {
		const result = encode(STANDING_ORDER_DATA);

		expect(result).toBeDefined();
		expect(typeof result).toBe("string");
		expect(result.length).toBeGreaterThan(0);
	});

	test("encodes direct debit", () => {
		const result = encode(DIRECT_DEBIT_DATA);

		expect(result).toBeDefined();
		expect(typeof result).toBe("string");
		expect(result.length).toBeGreaterThan(0);
	});

	test("encodes with Version 1.2.0 by default", () => {
		const result = encode(MINIMAL_PAYMENT);

		expect(result).toBeDefined();
		expect(result.startsWith("08")).toBe(true);
	});

	test("encodes with Version 1.1.0 when specified", () => {
		const result = encode(MINIMAL_PAYMENT, { version: Version["1.1.0"] });
		const decoded = decode(result);

		expect(result).toBeDefined();
		expect(result.startsWith("04")).toBe(true);
		expect(decoded.payments).toHaveLength(1);
	});
});

describe("encode bank account form", () => {
	test("encodes a printed IBAN and a lowercase BIC in their electronic form", () => {
		const data = buildDataModel({
			payments: [buildPaymentOrder({
				bankAccounts: [{ iban: "sk96 1100 0000 0029 1859 9669", bic: "tatrskbx" }],
			})],
		});

		const decoded = decode(encode(data));

		expect(decoded.payments[0].bankAccounts).toEqual([
			{ iban: "SK9611000000002918599669", bic: "TATRSKBX" },
		]);
	});
});

describe("encode error cases", () => {
	test("invalid IBAN in bank account", () => {
		const data = buildDataModel({
			payments: [buildPaymentOrder({
				bankAccounts: [{ iban: "INVALID" }],
			})],
		});

		expect(() => encode(data)).toThrow();
	});
});

describe("encode partial options", () => {
	const invalidIban = () =>
		buildDataModel({
			payments: [buildPaymentOrder({
				bankAccounts: [{ iban: "INVALID" }],
			})],
		});

	test.each([
		["version", { version: Version["1.1.0"] }],
		["deburr", { deburr: false }],
		["empty options", {}],
	])("validates when only %s is passed", (_name, options) => {
		const data = invalidIban();

		expect(() => encode(data, options)).toThrow();
	});

	test("skips validation only when validate is false", () => {
		const data = invalidIban();

		const result = encode(data, { validate: false });

		expect(result.length).toBeGreaterThan(0);
	});

	test.each([
		["version", { version: Version["1.1.0"] }],
		["validate", { validate: true }],
	])("removes diacritics when only %s is passed", (_name, options) => {
		const data = buildDataModel({
			payments: [buildPaymentOrder({
				beneficiary: { name: "Ján Kováč" },
			})],
		});

		const decoded = decode(encode(data, options));

		expect(decoded.payments[0].beneficiary?.name).toBe("Jan Kovac");
	});

	test("preserves diacritics only when deburr is false", () => {
		const data = buildDataModel({
			payments: [buildPaymentOrder({
				beneficiary: { name: "Ján Kováč" },
			})],
		});

		const decoded = decode(encode(data, { deburr: false }));

		expect(decoded.payments[0].beneficiary?.name).toBe("Ján Kováč");
	});
});

describe("encode property based", () => {
	test("encode always returns valid base32hex string", () => {
		const validIbans = [
			TEST_IBANS.SK_VALID,
			TEST_IBANS.CZ_VALID,
			TEST_IBANS.AT_VALID,
		];

		const validCurrencies = [CurrencyCode.EUR, CurrencyCode.USD, CurrencyCode.CZK];

		for (let i = 0; i < 50; i++) {
			const randomData = buildDataModel({
				invoiceId: `test-${i}`,
				payments: [buildPaymentOrder({
					amount: Math.round(Math.random() * 10_000) / 100,
					variableSymbol: String(Math.floor(Math.random() * 999_999)),
					currencyCode: validCurrencies[Math.floor(Math.random() * validCurrencies.length)],
					bankAccounts: [{
						iban: validIbans[Math.floor(Math.random() * validIbans.length)],
					}],
				})],
			});

			const encoded = encode(randomData);

			expect(typeof encoded).toBe("string");
			expect(encoded.length).toBeGreaterThan(0);
			expect(/^[0-9A-Z]+$/i.test(encoded)).toBe(true);
		}
	});
});

describe("encode serialization", () => {
	test("serializes payment order", () => {
		const result = serialize(PAYMENT_ORDER_FIXTURE);
		expect(result).toBe(PAYMENT_ORDER_SERIALIZED);
	});

	test("serializes standing order", () => {
		const result = serialize(STANDING_ORDER_FIXTURE);
		expect(result).toBe(STANDING_ORDER_SERIALIZED);
	});

	test("serializes direct debit", () => {
		const result = serialize(DIRECT_DEBIT_FIXTURE);
		expect(result).toBe(DIRECT_DEBIT_SERIALIZED);
	});
});

describe("encode diacritic removal", () => {
	test("removes diacritics from payload", () => {
		const input = JSON.parse(JSON.stringify(PAYMENT_ORDER_WITH_DIACRITICS_FIXTURE));
		removeDiacritics(input);

		expect(input).toEqual(PAYMENT_ORDER_WITHOUT_DIACRITICS_EXPECTED);
	});

	test("preserves the diacritics of the model passed to encode", () => {
		const input = JSON.parse(JSON.stringify(PAYMENT_ORDER_WITH_DIACRITICS_FIXTURE));

		const encoded = encode(input);

		expect(input.payments[0].paymentNote).toBe("Príspevok na kávu");
		expect(input.payments[0].beneficiary).toEqual({
			name: "Ján Kováč",
			city: "Košice",
			street: "Štúrova 27",
		});
		expect(decode(encoded)).toEqual(PAYMENT_ORDER_WITHOUT_DIACRITICS_EXPECTED);
	});
});

describe("date conversion", () => {
	test("should convert paymentDueDate from ISO 8601 to YYYYMMDD", () => {
		const dataModel = buildDataModel({
			payments: [buildPaymentOrder({
				paymentDueDate: "20241231",
			})],
		});

		const serialized = serialize(dataModel);

		expect(serialized).toContain("20241231");
	});

	test("should convert lastDate from ISO 8601 to YYYYMMDD", () => {
		const dataModel = buildDataModel({
			payments: [buildPaymentOrder({
				type: 2,
				day: 15,
				month: 1,
				periodicity: "1",
				lastDate: "20241011",
			})],
		});

		const serialized = serialize(dataModel);
		expect(serialized).toContain("20241011");
	});

	test("should handle undefined paymentDueDate", () => {
		const dataModel = buildDataModel({
			payments: [buildPaymentOrder({
				paymentDueDate: undefined,
			})],
		});

		const serialized = serialize(dataModel);

		expect(serialized).toBeTruthy();
		expect(serialized).toContain("\t\t");
	});

	test("should handle undefined lastDate", () => {
		const dataModel = buildDataModel({
			payments: [buildPaymentOrder({
				type: 2,
				day: 15,
				month: 1,
				periodicity: "1",
				lastDate: undefined,
			})],
		});

		const serialized = serialize(dataModel);

		expect(serialized).toBeTruthy();
	});

	test("should round-trip paymentDueDate through encode/decode", () => {
		const input = buildDataModel({
			payments: [buildPaymentOrder({
				paymentDueDate: "20241231",
			})],
		});

		const encoded = encode(input);
		const decoded = decode(encoded);

		expect(decoded.payments[0].paymentDueDate).toBe("20241231");
	});

	test("should round-trip lastDate through encode/decode", () => {
		const input = buildDataModel({
			payments: [buildPaymentOrder({
				type: 2,
				day: 15,
				month: 1,
				periodicity: "m",
				lastDate: "20241011",
			})],
		});

		const encoded = encode(input);
		const decoded = decode(encoded);

		const standingOrder = decoded.payments[0] as any;
		expect(standingOrder.lastDate).toBe("20241011");
	});
});

describe("encode wire format stability", () => {
	test("produces the expected QR string for known fixtures", () => {
		for (const [name, model, expected] of WIRE_FORMAT_TEST_CASES) {
			const result = encode(structuredClone(model));

			expect(result, name).toBe(expected);
		}
	});

	test("stores the uncompressed payload length in the header", () => {
		const model = structuredClone(VALID_PAYMENT_ORDER);
		const expected = addChecksum(serialize(model)).byteLength;

		const bytes = base32hex.decode(encode(model));
		const payloadLength = bytes[2] | (bytes[3] << 8);

		expect(payloadLength).toBe(expected);
	});
});

describe("encode enum key names", () => {
	test("encodes standing order month and periodicity key names", () => {
		const data = buildDataModel({
			payments: [{
				...buildPaymentOrder(),
				type: PaymentOptions.StandingOrder,
				day: 15,
				month: "January",
				periodicity: "Monthly",
			}],
		});

		const decoded = decode(encode(data));
		const payment = decoded.payments[0] as StandingOrder;

		expect(payment.month).toBe(Month.January);
		expect(payment.periodicity).toBe(Periodicity.Monthly);
	});

	test.each(
		[
			["Sepa", "Recurrent", DirectDebitScheme.Sepa, DirectDebitType.Recurrent],
			["Other", "OneOff", DirectDebitScheme.Other, DirectDebitType.OneOff],
		] as const,
	)(
		"encodes direct debit key names %s and %s",
		(schemeKey, typeKey, expectedScheme, expectedType) => {
			const data = buildDataModel({
				payments: [{
					...buildPaymentOrder(),
					type: PaymentOptions.DirectDebit,
					directDebitScheme: schemeKey,
					directDebitType: typeKey,
				}],
			});

			const decoded = decode(encode(data));
			const payment = decoded.payments[0] as DirectDebit;

			expect(payment.directDebitScheme).toBe(expectedScheme);
			expect(payment.directDebitType).toBe(expectedType);
		},
	);

	test("writes a missing direct debit scheme and type as Other and OneOff, like Go", () => {
		const data = buildDataModel({
			payments: [{
				...buildPaymentOrder(),
				type: PaymentOptions.DirectDebit,
			}],
		});

		const decoded = decode(encode(data));
		const payment = decoded.payments[0] as DirectDebit;

		expect(payment.directDebitScheme).toBe(DirectDebitScheme.Other);
		expect(payment.directDebitType).toBe(DirectDebitType.OneOff);
	});

	test("writes a zero standing order day and month as missing, like Go", () => {
		const data = buildDataModel({
			payments: [{
				...buildPaymentOrder(),
				type: PaymentOptions.StandingOrder,
				day: 0,
				month: 0,
				periodicity: "Monthly",
			}],
		});

		const decoded = decode(encode(data, { validate: false }));
		const payment = decoded.payments[0] as StandingOrder;

		expect(payment.day).toBeUndefined();
		expect(payment.month).toBeUndefined();
	});

	test("ignores prototype keys on enum lookups", () => {
		const data = buildDataModel({
			payments: [{
				...buildPaymentOrder(),
				type: PaymentOptions.DirectDebit,
				directDebitScheme: "toString" as unknown as DirectDebit["directDebitScheme"],
				directDebitType: "constructor" as unknown as DirectDebit["directDebitType"],
			}],
		});

		const decoded = decode(encode(data));
		const payment = decoded.payments[0] as DirectDebit;

		expect(payment.directDebitScheme).toBeUndefined();
		expect(payment.directDebitType).toBeUndefined();
	});
});
