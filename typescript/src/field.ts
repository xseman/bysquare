/**
 * Sanitize field value by replacing tab characters with space.
 *
 * @see 3.8.
 */
export function sanitize(value: string | undefined): string | undefined {
	return value?.replaceAll("\t", " ");
}

/**
 * Print an IBAN or a BIC in its electronic form, without whitespace or
 * hyphens and with the letters a to z in upper case. The validation accepts
 * the printed form ("SK96 1100 ..."), which banking apps do not read from a
 * QR.
 *
 * Only a to z are upper-cased: on other letters toUpperCase and the
 * strings.ToUpper of Go disagree (ß becomes SS in one and stays in the
 * other), and the payload would differ between the implementations.
 *
 * @see Table 15 fields #13, #14
 */
export function formatAccountCode(value: string | undefined): string | undefined {
	const joined = value?.replace(/[\s-]/g, "");

	return joined?.replace(/[a-z]/g, (letter) => letter.toUpperCase());
}

/**
 * The decimal places a number field may carry: the specification writes the
 * format as #.########.
 *
 * @see Table 8
 */
const MAX_DECIMALS = 8;

/**
 * The characters a number field may take written out.
 *
 * @see Table 15 field #4
 */
const MAX_AMOUNT_LENGTH = 15;

/**
 * Print an optional number field, nothing for zero. Go keeps these fields as
 * float64, which cannot tell zero from a missing value, so both
 * implementations write zero as a missing field.
 *
 * @see 3.8.
 */
export function formatDecimal(value: number | undefined): string | undefined {
	if (value === undefined || value === 0) {
		return undefined;
	}

	return formatDecimalRequired(value);
}

/**
 * Print a number field that is always present, zero included, rounded to
 * MAX_DECIMALS and without the trailing zeros, so a float artifact such as
 * 0.1 + 0.2 does not reach the payload. The field is an xs:decimal, so a
 * small value such as 0.0000001 is written out in full and never as 1e-7.
 */
export function formatDecimalRequired(value: number): string {
	const fixed = value.toFixed(MAX_DECIMALS);

	// The shortest form of the rounded value: toFixed alone prints the noise
	// of a double from about 1e8 on, 123456789012.34 as 123456789012.33999634.
	const shortest = Number(fixed).toString();
	if (!shortest.includes("e")) {
		return shortest;
	}

	// toString switches to an exponent below 1e-6, toFixed from 1e21 on.
	return fixed.includes("e") ? fixed : fixed.replace(/\.?0+$/, "");
}

/**
 * Checks that the amount is a finite number, not negative, and at most
 * MAX_AMOUNT_LENGTH characters written out. Zero is accepted.
 *
 * @see Table 15 field #4
 */
export function isValidAmount(amount: number): boolean {
	if (!Number.isFinite(amount) || amount < 0) {
		return false;
	}

	// toFixed switches to an exponent from 1e21 on, which xs:decimal has not.
	const printed = formatDecimalRequired(amount);

	return !printed.includes("e") && printed.length <= MAX_AMOUNT_LENGTH;
}

/**
 * Reads a count field capped at max: 0 for an empty, unreadable or negative
 * one, as Go's strconv.Atoi reads it.
 */
export function decodeCount(value: string | undefined, max: number): number {
	return /^\+?\d+$/.test(value ?? "") ? Math.min(Number(value), max) : 0;
}

export function decodeNumber(value: string | undefined): number | undefined {
	return value?.length ? Number(value) : undefined;
}

export function decodeString(value: string | undefined): string | undefined {
	return value?.length ? value : undefined;
}

/**
 * Checks that the date is YYYYMMDD and names a real calendar day, leap years
 * and month lengths included.
 */
export function isValidDate(date: string): boolean {
	if (!/^\d{8}$/.test(date)) {
		return false;
	}

	const year = Number(date.substring(0, 4));
	const month = Number(date.substring(4, 6));
	const day = Number(date.substring(6, 8));

	// setUTCFullYear takes the year as written, Date.UTC reads 0 to 99 as 19xx.
	const parsed = new Date(0);
	parsed.setUTCFullYear(year, month - 1, day);

	return parsed.getUTCMonth() === month - 1 && parsed.getUTCDate() === day;
}

/**
 * Two letters of the country, two check digits and 11 to 30 characters of
 * the account number, 15 to 34 in all (ISO 13616). The length and the format
 * a country uses are not checked: a list of countries goes stale and then
 * rejects a valid IBAN.
 */
const IBAN_PATTERN = /^[A-Z]{2}\d{2}[A-Z0-9]{11,30}$/;

/**
 * Checks the IBAN in the form formatAccountCode writes: its shape and the
 * MOD-97 checksum of ISO 13616.
 */
export function isValidIban(iban: string): boolean {
	const electronic = formatAccountCode(iban)!;
	if (!IBAN_PATTERN.test(electronic)) {
		return false;
	}

	// ISO 13616 MOD 97-10 check digits are 98 - (n mod 97), strictly 02..98.
	const checkDigits = electronic.substring(2, 4);
	if (checkDigits < "02" || checkDigits > "98") {
		return false;
	}

	// The checksum reads the IBAN with its first four characters moved to the
	// end and each letter as two digits, A as 10 up to Z as 35.
	const rearranged = electronic.substring(4) + electronic.substring(0, 4);

	let remainder = 0;
	for (const character of rearranged) {
		const value = Number.parseInt(character, 36);
		const shift = value > 9 ? 100 : 10;

		remainder = (remainder * shift + value) % 97;
	}

	return remainder === 1;
}

/**
 * Four letters of the bank, two of the country, two characters of the
 * location and an optional branch of three. The country is not checked
 * against ISO 3166.
 */
const BIC_PATTERN = /^[A-Za-z]{6}[A-Za-z0-9]{2}([A-Za-z0-9]{3})?$/;

/**
 * Checks the shape of a BIC (ISO 9362), in either case.
 */
export function isValidBic(bic: string): boolean {
	return BIC_PATTERN.test(bic);
}

/**
 * Checks that the currency code is three upper-case letters. The codes of
 * ISO 4217 are not listed: the list changes about once a year, and a stale
 * one rejects a valid currency.
 */
export function isValidCurrencyCode(code: string): boolean {
	return /^[A-Z]{3}$/.test(code);
}
