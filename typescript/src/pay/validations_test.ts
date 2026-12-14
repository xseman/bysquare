/**
 * Tests for the validations module.
 *
 * Covers:
 * - IBAN validation (format, checksum)
 * - BIC validation
 * - Currency code validation
 * - Payment and DataModel validation
 * - ValidationError handling and path verification
 *
 * The format checks themselves are covered in field_test.ts by the cases the
 * Go tests read too.
 */

import {
	describe,
	expect,
	test,
} from "bun:test";

import { ValidationError } from "../errors.js";
import {
	buildDataModel,
	buildPaymentOrder,
	CURRENCY_TEST_CASES,
	IBAN_TEST_CASES,
	MINIMAL_PAYMENT,
	TEST_BICS,
	TEST_IBANS,
	VALID_PAYMENT_ORDER,
} from "./testdata/index.js";
import {
	CurrencyCode,
	PaymentOptions,
} from "./types.js";
import {
	validateBankAccount,
	validateDataModel,
	validateSimplePayment,
} from "./validations.js";

describe("validateBankAccount", () => {
	test.each(IBAN_TEST_CASES)("$name", ({ iban, shouldPass }) => {
		const bankAccount = { iban };

		if (shouldPass) {
			expect(() => validateBankAccount(bankAccount, "test")).not.toThrow();
		} else {
			expect(() => validateBankAccount(bankAccount, "test")).toThrow(ValidationError);
		}
	});

	test("handles IBAN with spaces", () => {
		const bankAccount = { iban: TEST_IBANS.SK_VALID_SPACED };

		expect(() => validateBankAccount(bankAccount, "test")).not.toThrow();
	});

	test("validates BIC when provided", () => {
		const bankAccount = { iban: TEST_IBANS.SK_VALID, bic: TEST_BICS.VALID };

		expect(() => validateBankAccount(bankAccount, "test")).not.toThrow();
	});

	test("rejects invalid BIC", () => {
		const bankAccount = { iban: TEST_IBANS.SK_VALID, bic: "INVALID" };

		expect(() => validateBankAccount(bankAccount, "test")).toThrow(ValidationError);
	});
});

describe("validateSimplePayment", () => {
	test("validates payment with valid data", () => {
		const payment = buildPaymentOrder();

		expect(() => validateSimplePayment(payment, "test")).not.toThrow();
	});

	test.each(CURRENCY_TEST_CASES)("$name", ({ currency, shouldPass }) => {
		const payment = buildPaymentOrder({ currencyCode: currency });

		if (shouldPass) {
			expect(() => validateSimplePayment(payment, "test")).not.toThrow();
		} else {
			expect(() => validateSimplePayment(payment, "test")).toThrow(ValidationError);
		}
	});

	test("validates multiple bank accounts", () => {
		const payment = buildPaymentOrder({
			bankAccounts: [
				{ iban: TEST_IBANS.SK_VALID },
				{ iban: TEST_IBANS.CZ_VALID },
			],
		});

		expect(() => validateSimplePayment(payment, "test")).not.toThrow();
	});

	test("rejects payment with invalid IBAN", () => {
		const payment = buildPaymentOrder({ bankAccounts: [{ iban: "INVALID" }] });

		expect(() => validateSimplePayment(payment, "test")).toThrow(ValidationError);
	});

	test("validates payment due date", () => {
		const payment = buildPaymentOrder({ paymentDueDate: "20241231" });

		expect(() => validateSimplePayment(payment, "test")).not.toThrow();
	});

	test("rejects invalid payment due date", () => {
		const payment = buildPaymentOrder({ paymentDueDate: "invalid-date" });

		expect(() => validateSimplePayment(payment, "test")).toThrow(ValidationError);
	});

	test("rejects payment without beneficiary name", () => {
		const payment = buildPaymentOrder({ beneficiary: { name: "" } });

		expect(() => validateSimplePayment(payment, "test")).toThrow(ValidationError);
	});

	test("rejects payment without beneficiary", () => {
		const payment = buildPaymentOrder({ beneficiary: undefined as any });

		expect(() => validateSimplePayment(payment, "test")).toThrow(ValidationError);
	});

	test("validates direct debit validTillDate", () => {
		const payment = buildPaymentOrder({
			type: PaymentOptions.DirectDebit,
			validTillDate: "20251231",
		});

		expect(() => validateSimplePayment(payment, "test")).not.toThrow();
	});

	test("rejects direct debit with invalid validTillDate", () => {
		const payment = buildPaymentOrder({
			type: PaymentOptions.DirectDebit,
			validTillDate: "not-a-date",
		});

		expect(() => validateSimplePayment(payment, "test")).toThrow(ValidationError);
	});

	test("rejects direct debit with impossible validTillDate", () => {
		const payment = buildPaymentOrder({
			type: PaymentOptions.DirectDebit,
			validTillDate: "20251332",
		});

		expect(() => validateSimplePayment(payment, "test")).toThrow(ValidationError);
	});
});

describe("validateSimplePayment amount", () => {
	test.each([
		["negative", -100],
		["NaN", NaN],
		["infinite", Infinity],
		["longer than 15 characters", 9_999_999_999_999_999],
	])("throws for a %s amount", (_name, amount) => {
		const payment = buildPaymentOrder({ amount });

		expect(() => validateSimplePayment(payment, "payments[0]")).toThrow(
			new ValidationError(
				"Invalid amount. Make sure it is not negative and has at most 15 characters.",
				"payments[0].amount",
			),
		);
	});

	test("throws for a negative maxAmount of a direct debit", () => {
		const payment = {
			...buildPaymentOrder(),
			type: PaymentOptions.DirectDebit,
			maxAmount: -1,
		};

		expect(() => validateSimplePayment(payment, "payments[0]")).toThrow(
			new ValidationError(
				"Invalid amount. Make sure it is not negative and has at most 15 characters.",
				"payments[0].maxAmount",
			),
		);
	});
});

describe("validateDataModel", () => {
	test("validates valid payment order", () => {
		expect(() => validateDataModel(VALID_PAYMENT_ORDER)).not.toThrow();
	});

	test("validates minimal payment", () => {
		expect(() => validateDataModel(MINIMAL_PAYMENT)).not.toThrow();
	});

	test("returns the same data model when valid", () => {
		const result = validateDataModel(VALID_PAYMENT_ORDER);

		expect(result).toBe(VALID_PAYMENT_ORDER);
	});

	test("validates multiple payments", () => {
		const dataModel = buildDataModel({
			payments: [
				buildPaymentOrder({ bankAccounts: [{ iban: TEST_IBANS.SK_VALID }] }),
				buildPaymentOrder({
					currencyCode: CurrencyCode.USD,
					bankAccounts: [{ iban: TEST_IBANS.CZ_VALID }],
				}),
			],
		});

		expect(() => validateDataModel(dataModel)).not.toThrow();
	});

	test("rejects data model with invalid payment", () => {
		const dataModel = buildDataModel({
			payments: [buildPaymentOrder({ currencyCode: "INVALID" as CurrencyCode })],
		});

		expect(() => validateDataModel(dataModel)).toThrow(ValidationError);
	});

	test("provides correct error path for nested validation errors", () => {
		const dataModel = buildDataModel({
			payments: [buildPaymentOrder({ bankAccounts: [{ iban: "INVALID" }] })],
		});

		try {
			validateDataModel(dataModel);
			expect.unreachable("Should have thrown");
		} catch (error) {
			expect(error).toBeInstanceOf(ValidationError);
			expect((error as ValidationError).path).toBe("payments[0].bankAccounts[0].iban");
		}
	});
});

describe("ValidationError", () => {
	test("contains correct message and path for currency error", () => {
		const dataModel = buildDataModel({
			payments: [buildPaymentOrder({ currencyCode: "NOTACURRENCY" as CurrencyCode })],
		});

		try {
			validateDataModel(dataModel);
			expect.unreachable("Should have thrown");
		} catch (error) {
			expect(error).toBeInstanceOf(ValidationError);
			expect((error as ValidationError).message).toContain("currency");
			expect((error as ValidationError).path).toBe("payments[0].currencyCode");
		}
	});

	test("contains correct message and path for IBAN error", () => {
		const bankAccount = { iban: "INVALID" };

		try {
			validateBankAccount(bankAccount, "test.bankAccount");
			expect.unreachable("Should have thrown");
		} catch (error) {
			expect(error).toBeInstanceOf(ValidationError);
			expect((error as ValidationError).message).toContain("Invalid IBAN");
			expect((error as ValidationError).path).toBe("test.bankAccount.iban");
		}
	});
});

/**
 * Tests documenting the permissive validation behavior.
 *
 * These tests serve as regression guards - validation accepts:
 * - any 3 uppercase letters as a currency code, the ISO 4217 list is not checked
 * - ISO 4217 "no currency" code XXX
 *
 * Fields NOT VALIDATED (permissive by design):
 * - variableSymbol, constantSymbol, specificSymbol (no pattern check)
 * - field lengths (no maxLength check)
 */
describe("permissive validation behavior", () => {
	test("accepts a currency code outside the ISO 4217 list", () => {
		const payment = buildPaymentOrder({ currencyCode: "ABC" as CurrencyCode });

		expect(() => validateSimplePayment(payment, "test")).not.toThrow();
	});

	test("accepts XXX currency code (valid ISO 4217 'no currency')", () => {
		const payment = buildPaymentOrder({ currencyCode: "XXX" as CurrencyCode });

		expect(() => validateSimplePayment(payment, "test")).not.toThrow();
	});

	test("does not validate symbol formats", () => {
		const payment = buildPaymentOrder({
			variableSymbol: "ABC with spaces!",
			constantSymbol: "XXXX",
			specificSymbol: "123-456",
		});

		expect(() => validateSimplePayment(payment, "test")).not.toThrow();
	});

	test("accepts a zero amount and a missing amount", () => {
		const zeroAmount = buildPaymentOrder({ amount: 0 });
		const missingAmount = buildPaymentOrder({ amount: undefined });

		expect(() => validateSimplePayment(zeroAmount, "test")).not.toThrow();
		expect(() => validateSimplePayment(missingAmount, "test")).not.toThrow();
	});

	test("does not validate field lengths", () => {
		const payment = buildPaymentOrder({
			paymentNote: "A".repeat(200),
			beneficiary: { name: "B".repeat(100) },
		});

		expect(() => validateSimplePayment(payment, "test")).not.toThrow();
	});

	test("does not validate invoiceId length", () => {
		const dataModel = buildDataModel({ invoiceId: "12345678901234567890" });

		expect(() => validateDataModel(dataModel)).not.toThrow();
	});

	test("validates extension fields on combined payment options", () => {
		const badStandingOrder = buildDataModel({
			payments: [{
				type: 3,
				currencyCode: "EUR",
				bankAccounts: [{ iban: TEST_IBANS.SK_VALID }],
				beneficiary: { name: "Test" },
				periodicity: "m",
				lastDate: "invalid",
			}],
		});
		const badDirectDebit = buildDataModel({
			payments: [{
				type: 5,
				currencyCode: "EUR",
				bankAccounts: [{ iban: TEST_IBANS.SK_VALID }],
				beneficiary: { name: "Test" },
				maxAmount: -10,
			}],
		});

		expect(() => validateDataModel(badStandingOrder)).toThrow(
			expect.objectContaining({ path: "payments[0].lastDate" }),
		);
		expect(() => validateDataModel(badDirectDebit)).toThrow(
			expect.objectContaining({ path: "payments[0].maxAmount" }),
		);
	});
});
