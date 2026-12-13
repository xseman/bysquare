import {
	describe,
	expect,
	test,
} from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

import {
	decodeCount,
	formatAccountCode,
	formatDecimal,
	formatDecimalRequired,
	isValidAmount,
	isValidBic,
	isValidCurrencyCode,
	isValidDate,
	isValidIban,
} from "./field.js";

type ValidationCase = {
	name: string;
	value: string;
	valid: boolean;
};

const SHARED_VALIDATIONS_PATH = join(import.meta.dir, "../../go/pkg/bysquare/internal/field/testdata/validations.json");

test("formatDecimal writes nothing for zero", () => {
	expect(formatDecimal(0)).toBeUndefined();
	expect(formatDecimal(-0)).toBeUndefined();
});

test("formatDecimalRequired prints zero", () => {
	expect(formatDecimalRequired(0)).toBe("0");
});

test("formatDecimal prints a whole number", () => {
	expect(formatDecimal(100)).toBe("100");
});

test("formatDecimal keeps two decimals", () => {
	expect(formatDecimal(100.5)).toBe("100.5");
});

test("formatDecimal keeps a large amount", () => {
	expect(formatDecimal(999999.99)).toBe("999999.99");
});

test("formatDecimal rounds a float artifact away", () => {
	expect(formatDecimal(0.1 + 0.2)).toBe("0.3");
});

test("formatDecimal rounds nine decimals to eight", () => {
	expect(formatDecimal(1.123456789)).toBe("1.12345679");
});

test("formatDecimal prints zero below eight decimals", () => {
	expect(formatDecimal(0.000000001)).toBe("0");
});

test("formatDecimal keeps a negative number", () => {
	expect(formatDecimal(-12.34)).toBe("-12.34");
});

test("formatDecimal leaves a missing value out", () => {
	expect(formatDecimal(undefined)).toBeUndefined();
});

test("formatDecimal prints a small value without an exponent", () => {
	expect(formatDecimal(0.0000001)).toBe("0.0000001");
});

test("formatDecimal prints a negative value that rounds to zero without the sign", () => {
	expect(formatDecimal(0.3 - 0.1 - 0.2)).toBe("0");
});

test("formatDecimal prints a large value with decimals without float noise", () => {
	expect(formatDecimal(123456789012.34)).toBe("123456789012.34");
});

test("formatDecimal keeps the zeros of a whole number", () => {
	expect(formatDecimal(1_000)).toBe("1000");
});

test.each([
	0,
	0.01,
	123.45,
	999_999_999_999_999,
	123456.12345678,
	123456789012.34,
	100000000.1,
])("isValidAmount accepts %p", (amount) => {
	expect(isValidAmount(amount)).toBe(true);
});

test.each([
	-0.01,
	-100,
	NaN,
	Infinity,
	-Infinity,
	9_999_999_999_999_999,
	1234567.12345678,
	1e21,
])("isValidAmount rejects %p", (amount) => {
	expect(isValidAmount(amount)).toBe(false);
});

test.each([
	["SK96 1100 0000 0029 1859 9669", "SK9611000000002918599669"],
	["SK96-1100-0000-0029-1859-9669", "SK9611000000002918599669"],
	["sk9611000000002918599669", "SK9611000000002918599669"],
	["tatrskbx", "TATRSKBX"],
	["SK96\t1100 0000 0029 1859 9669", "SK9611000000002918599669"],
	["SK96\u00a01100\u00a00000\u00a00029\u00a01859\u00a09669", "SK9611000000002918599669"],
	["\ufeffSK9611000000002918599669", "SK9611000000002918599669"],
	["straße", "STRAßE"],
])("formatAccountCode prints %p in its electronic form", (input, expected) => {
	expect(formatAccountCode(input)).toBe(expected);
});

test("formatAccountCode leaves a missing value out", () => {
	expect(formatAccountCode(undefined)).toBeUndefined();
});

test.each([
	["3", 3],
	["+3", 3],
	["004", 4],
	["9", 5],
	["", 0],
	[undefined, 0],
	["-1", 0],
	["1.5", 0],
	[" 3", 0],
	["0x10", 0],
	["1e2", 0],
])("decodeCount reads %p capped at 5 as %p", (value, expected) => {
	expect(decodeCount(value, 5)).toBe(expected);
});

/**
 * The cases both implementations must agree on. The file sits in the Go
 * module, where the test cache of Go sees it change.
 */
describe("shared validations", () => {
	const checks: Record<string, (value: string) => boolean> = {
		iban: isValidIban,
		bic: isValidBic,
		currencyCode: isValidCurrencyCode,
		date: isValidDate,
	};

	const content = readFileSync(SHARED_VALIDATIONS_PATH, "utf8");
	const groups: Record<string, ValidationCase[]> = JSON.parse(content);

	test("covers every check", () => {
		const names = Object.keys(groups).sort();

		expect(names).toEqual(Object.keys(checks).sort());
	});

	for (const [group, cases] of Object.entries(groups)) {
		test.each(cases)(`${group}: $name`, ({ value, valid }) => {
			const result = checks[group]!(value);

			expect(result).toBe(valid);
		});
	}
});
