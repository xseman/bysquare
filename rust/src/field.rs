//! Shared field formatting, parsing, and validation helpers.

/// Maximum decimal places a numeric field may carry (`#.########`).
///
/// `@see Table 8`
const MAX_DECIMALS: usize = 8;

/// Maximum printed character length of a monetary amount field.
///
/// `@see Table 15 field #4`
const MAX_AMOUNT_LENGTH: usize = 15;

/// Replaces tab separators inside a value with spaces.
///
/// `@see 3.8.`
pub fn sanitize(s: &str) -> String {
    s.replace('\t', " ")
}

fn is_account_code_separator(ch: char) -> bool {
    match ch {
        '-' | '\u{FEFF}' => true,
        '\u{0085}' => false,
        _ => ch.is_whitespace(),
    }
}

/// Formats an IBAN or BIC in its electronic form: removes whitespace and
/// hyphens and upper-cases ASCII `a..=z` only, matching the TypeScript and Go
/// implementations.
///
/// `@see Table 15 fields #13, #14`
pub fn format_account_code(s: &str) -> String {
    let mut out = String::with_capacity(s.len());

    for ch in s.chars() {
        if is_account_code_separator(ch) {
            continue;
        }

        if ch.is_ascii_lowercase() {
            out.push(ch.to_ascii_uppercase());
        } else {
            out.push(ch);
        }
    }

    out
}

/// Formats an optional integer, returning an empty string for `0`.
pub fn format_int(n: i64) -> String {
    if n == 0 { String::new() } else { n.to_string() }
}

/// Formats an optional float, returning an empty string for `0.0`.
pub fn format_float(f: f64) -> String {
    if f == 0.0 {
        String::new()
    } else {
        format_float_required(f)
    }
}

/// Formats a required numeric field rounded to 8 decimal places in shortest
/// decimal notation without scientific notation.
pub fn format_float_required(f: f64) -> String {
    let fixed = format!("{f:.MAX_DECIMALS$}");
    let rounded: f64 = fixed.parse().unwrap_or(f);

    if rounded == 0.0 {
        return "0".to_owned();
    }

    format!("{rounded}")
}

/// Checks that `f` is finite, non-negative, and at most 15 printed characters.
///
/// `@see Table 15 field #4`
pub fn is_valid_amount(f: f64) -> bool {
    if !f.is_finite() || f < 0.0 {
        return false;
    }

    let printed = format_float_required(f);

    !printed.contains(['e', 'E']) && printed.len() <= MAX_AMOUNT_LENGTH
}

/// Parses an integer field, returning `0` when empty or unreadable.
pub fn parse_number(s: &str) -> i64 {
    s.parse::<i64>().unwrap_or(0)
}

/// Parses a floating-point field, returning `0.0` when empty or unreadable.
pub fn parse_float(s: &str) -> f64 {
    s.parse::<f64>().unwrap_or(0.0)
}

/// Reads a non-negative count field capped at `max`, matching `decodeCount`
/// in TypeScript and `min(strconv.Atoi, len(data))` in Go.
pub fn decode_count(s: &str, max: usize) -> usize {
    let digits = s.strip_prefix('+').unwrap_or(s);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return 0;
    }

    digits.parse::<usize>().unwrap_or(max).min(max)
}

/// Validates an IBAN using format checks (ISO 13616, 15..=34 characters) and
/// the MOD-97-10 checksum.
pub fn is_valid_iban(iban: &str) -> bool {
    let cleaned: String = iban
        .chars()
        .filter(|&c| c != ' ')
        .map(|c| c.to_ascii_uppercase())
        .collect();

    let bytes = cleaned.as_bytes();
    if bytes.len() < 15 || bytes.len() > 34 {
        return false;
    }

    if !bytes[0].is_ascii_uppercase()
        || !bytes[1].is_ascii_uppercase()
        || !bytes[2].is_ascii_digit()
        || !bytes[3].is_ascii_digit()
        || !bytes[4..]
            .iter()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
    {
        return false;
    }

    let mut remainder: u32 = 0;
    for &b in bytes[4..].iter().chain(&bytes[..4]) {
        if b.is_ascii_uppercase() {
            let val = u32::from(b - b'A') + 10;
            remainder = (remainder * 100 + val) % 97;
        } else {
            let digit = u32::from(b - b'0');
            remainder = (remainder * 10 + digit) % 97;
        }
    }

    remainder == 1
}

/// Validates a BIC/SWIFT code (ISO 9362, 8 or 11 characters).
pub fn is_valid_bic(bic: &str) -> bool {
    let bytes = bic.as_bytes();
    if bytes.len() != 8 && bytes.len() != 11 {
        return false;
    }

    bytes[0..6].iter().all(u8::is_ascii_alphabetic)
        && bytes[6..].iter().all(u8::is_ascii_alphanumeric)
}

/// Predicate for `serde(skip_serializing_if)` on optional `f64` fields.
#[allow(clippy::trivially_copy_pass_by_ref)] // serde skip_serializing_if requires &T
pub fn is_zero_f64(v: &f64) -> bool {
    *v == 0.0
}

/// Validates a 3-letter uppercase ISO 4217 currency code.
pub fn is_valid_currency_code(code: &str) -> bool {
    let bytes = code.as_bytes();

    bytes.len() == 3 && bytes.iter().all(u8::is_ascii_uppercase)
}

/// Validates a 3-letter uppercase country code (ISO 3166-1 alpha-3).
pub fn is_valid_country_code(code: &str) -> bool {
    let bytes = code.as_bytes();

    bytes.len() == 3 && bytes.iter().all(u8::is_ascii_uppercase)
}

/// Validates a `YYYYMMDD` calendar date, accounting for month lengths and leap
/// years.
pub fn is_valid_date(date: &str) -> bool {
    let bytes = date.as_bytes();
    if bytes.len() != 8 || !bytes.iter().all(u8::is_ascii_digit) {
        return false;
    }

    let Ok(year) = date[0..4].parse::<u32>() else {
        return false;
    };
    let Ok(month) = date[4..6].parse::<u32>() else {
        return false;
    };
    let Ok(day) = date[6..8].parse::<u32>() else {
        return false;
    };

    if !(1..=12).contains(&month) || day == 0 {
        return false;
    }

    let is_leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap => 29,
        2 => 28,
        _ => return false,
    };

    day <= max_day
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_float_required_matches_ts_and_go() {
        let cases = [
            (0.0, "0"),
            (100.0, "100"),
            (100.5, "100.5"),
            (999_999.99, "999999.99"),
            (0.1 + 0.2, "0.3"),
            (1.123_456_789, "1.12345679"),
            (0.000_000_001, "0"),
            (-12.34, "-12.34"),
            (123_456_789_012.34, "123456789012.34"),
            (0.000_000_1, "0.0000001"),
            (-0.000_000_001, "0"),
        ];

        for (input, want) in cases {
            assert_eq!(format_float_required(input), want, "input: {input}");
        }
    }

    #[test]
    fn format_account_code_matches_ts_and_go() {
        let cases = [
            ("SK96 1100 0000 0029 1859 9669", "SK9611000000002918599669"),
            ("SK96-1100-0000-0029-1859-9669", "SK9611000000002918599669"),
            ("sk9611000000002918599669", "SK9611000000002918599669"),
            ("tatrskbx", "TATRSKBX"),
            ("SK96\t1100 0000 0029 1859 9669", "SK9611000000002918599669"),
            (
                "SK96\u{00a0}1100\u{00a0}0000\u{00a0}0029\u{00a0}1859\u{00a0}9669",
                "SK9611000000002918599669",
            ),
            (
                "\u{feff}SK9611000000002918599669",
                "SK9611000000002918599669",
            ),
            ("straße", "STRAßE"),
            ("", ""),
        ];

        for (input, want) in cases {
            assert_eq!(format_account_code(input), want, "input: {input:?}");
        }
    }

    #[test]
    fn decode_count_matches_ts_and_go() {
        let cases = [
            ("3", 3),
            ("+3", 3),
            ("004", 4),
            ("9", 5),
            ("", 0),
            ("-1", 0),
            ("1.5", 0),
            (" 3", 0),
            ("0x10", 0),
            ("1e2", 0),
        ];

        for (input, want) in cases {
            assert_eq!(decode_count(input, 5), want, "input: {input:?}");
        }
    }

    #[test]
    fn amount_validation_matches_ts_and_go() {
        for valid in [
            0.0,
            0.01,
            123.45,
            999_999_999_999_999.0,
            123_456.123_456_78,
            123_456_789_012.34,
            100_000_000.1,
        ] {
            assert!(is_valid_amount(valid), "expected valid: {valid}");
        }

        for invalid in [
            -0.01,
            -100.0,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            10_000_000_000_000_000.0,
            1_234_567.123_456_78,
            1e21,
        ] {
            assert!(!is_valid_amount(invalid), "expected invalid: {invalid}");
        }
    }

    #[test]
    fn iban_bic_currency_date_validation() {
        assert!(is_valid_iban("SK3112000000198742637541"));
        assert!(is_valid_iban("SK31 1200 0000 1987 4263 7541"));
        assert!(is_valid_iban("sk3112000000198742637541"));
        assert!(is_valid_iban("CZ6508000000192000145399"));
        assert!(is_valid_iban("DE89370400440532013000"));
        assert!(!is_valid_iban(""));
        assert!(!is_valid_iban("AA481"));
        assert!(!is_valid_iban("SK3112000000198742637542"));
        assert!(!is_valid_iban("SK31-1200-0000-1987-4263-7541"));

        assert!(is_valid_bic("TATRSKBX"));
        assert!(is_valid_bic("TATRSKBXXXX"));
        assert!(is_valid_bic("tatrskbx"));
        assert!(!is_valid_bic(""));
        assert!(!is_valid_bic("TAT1SKBX"));
        assert!(!is_valid_bic("TATR-SKBX"));

        assert!(is_valid_currency_code("EUR"));
        assert!(!is_valid_currency_code("eur"));
        assert!(!is_valid_currency_code("EURO"));

        assert!(is_valid_date("20240229"));
        assert!(is_valid_date("20231231"));
        assert!(!is_valid_date("20230229"));
        assert!(!is_valid_date("20240431"));
        assert!(!is_valid_date("2024-01-01"));
    }
}
