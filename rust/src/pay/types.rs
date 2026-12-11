//! Data types and constants for PAY by square.

use std::ops::{BitOr, BitOrAssign};

use serde::{Deserialize, Serialize};

use crate::field::is_zero_f64;

#[allow(clippy::trivially_copy_pass_by_ref)] // serde skip_serializing_if requires &T
fn is_zero_u8(v: &u8) -> bool {
    *v == 0
}

/// Calendar month bit-flag; a standing order combines several with bitwise OR.
///
/// `@see Appendix A, Table 10`
/// `@see 3.7.`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Month(pub u16);

impl Month {
    /// January (`1 << 0`).
    pub const JANUARY: Self = Self(0b0000_0000_0001);
    /// February (`1 << 1`).
    pub const FEBRUARY: Self = Self(0b0000_0000_0010);
    /// March (`1 << 2`).
    pub const MARCH: Self = Self(0b0000_0000_0100);
    /// April (`1 << 3`).
    pub const APRIL: Self = Self(0b0000_0000_1000);
    /// May (`1 << 4`).
    pub const MAY: Self = Self(0b0000_0001_0000);
    /// June (`1 << 5`).
    pub const JUNE: Self = Self(0b0000_0010_0000);
    /// July (`1 << 6`).
    pub const JULY: Self = Self(0b0000_0100_0000);
    /// August (`1 << 7`).
    pub const AUGUST: Self = Self(0b0000_1000_0000);
    /// September (`1 << 8`).
    pub const SEPTEMBER: Self = Self(0b0001_0000_0000);
    /// October (`1 << 9`).
    pub const OCTOBER: Self = Self(0b0010_0000_0000);
    /// November (`1 << 10`).
    pub const NOVEMBER: Self = Self(0b0100_0000_0000);
    /// December (`1 << 11`).
    pub const DECEMBER: Self = Self(0b1000_0000_0000);

    /// Returns `true` when no month bits are set.
    #[allow(clippy::trivially_copy_pass_by_ref)] // serde skip_serializing_if requires &T
    pub fn is_empty(&self) -> bool {
        self.0 == 0
    }
}

impl BitOr for Month {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for Month {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

/// Standing order periodicity codes.
///
/// `@see Appendix A, Table 9`
pub mod periodicity {
    /// Daily (`"d"`).
    pub const DAILY: &str = "d";
    /// Weekly (`"w"`).
    pub const WEEKLY: &str = "w";
    /// Biweekly (`"b"`).
    pub const BIWEEKLY: &str = "b";
    /// Monthly (`"m"`).
    pub const MONTHLY: &str = "m";
    /// Bimonthly (`"B"`).
    pub const BIMONTHLY: &str = "B";
    /// Quarterly (`"q"`).
    pub const QUARTERLY: &str = "q";
    /// Semiannually (`"s"`).
    pub const SEMIANNUALLY: &str = "s";
    /// Annually (`"a"`).
    pub const ANNUALLY: &str = "a";
}

/// Day of month (`1..=31`) or day of week (`1 = Monday ..= 7 = Sunday`) for
/// standing orders.
///
/// `@see Table 15 field #16`
/// `@see 2.5.`
pub type Day = u8;

/// Payment options classifier; values combine by summing/bitwise OR.
///
/// `@see Appendix A, Table 11`
/// `@see Table 15 field #3`
/// `@see 2.1.`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PaymentOptions(pub u8);

impl PaymentOptions {
    /// Single payment order (`1`).
    pub const PAYMENT_ORDER: Self = Self(0b0000_0001);
    /// Standing order (`2`).
    pub const STANDING_ORDER: Self = Self(0b0000_0010);
    /// Direct debit (`4`).
    pub const DIRECT_DEBIT: Self = Self(0b0000_0100);
}

impl BitOr for PaymentOptions {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for PaymentOptions {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

/// Recipient bank account (`IBAN` and optional `BIC`).
///
/// `@see Table 15 fields #13-14`
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BankAccount {
    /// Account number in ISO 13616 IBAN format (15 to 34 characters).
    pub iban: String,
    /// Optional bank ISO 9362 (SWIFT/BIC) code (8 or 11 characters).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub bic: String,
}

/// Direct debit scheme.
///
/// `@see Appendix A, Table 13`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DirectDebitScheme(pub u8);

impl DirectDebitScheme {
    /// Other scheme (`0`).
    pub const OTHER: Self = Self(0x00);
    /// SEPA direct debit scheme (`1`).
    pub const SEPA: Self = Self(0x01);

    #[allow(clippy::trivially_copy_pass_by_ref)] // serde skip_serializing_if requires &T
    fn is_zero(&self) -> bool {
        self.0 == 0
    }
}

/// Direct debit type.
///
/// `@see Appendix A, Table 12`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DirectDebitType(pub u8);

impl DirectDebitType {
    /// One-off direct debit (`0`).
    pub const ONE_OFF: Self = Self(0x00);
    /// Recurrent direct debit (`1`).
    pub const RECURRENT: Self = Self(0x01);

    #[allow(clippy::trivially_copy_pass_by_ref)] // serde skip_serializing_if requires &T
    fn is_zero(&self) -> bool {
        self.0 == 0
    }
}

/// Payment beneficiary (name and optional address).
///
/// `@see Table 15 fields #31-33`
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Beneficiary {
    /// Beneficiary name, up to 70 characters (required since version 1.2.0).
    #[serde(default)]
    pub name: String,
    /// Optional street address, up to 70 characters.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub street: String,
    /// Optional city, up to 70 characters.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub city: String,
}

/// A single payment entry (payment order, standing order, or direct debit).
///
/// `@see Table 15`
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Payment {
    /// Kind of payment ([`PaymentOptions`]).
    #[serde(rename = "type")]
    pub r#type: PaymentOptions,

    /// Payment amount (non-negative, at most 15 printed characters; `0.0` leaves
    /// the field blank).
    #[serde(default)]
    pub amount: f64,

    /// Three-letter ISO 4217 currency code (for example, `"EUR"`).
    #[serde(default)]
    pub currency_code: String,

    /// Due date as `YYYYMMDD`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub payment_due_date: String,

    /// Variable symbol, up to 10 digits.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub variable_symbol: String,

    /// Constant symbol, up to 4 digits.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub constant_symbol: String,

    /// Specific symbol, up to 10 digits.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub specific_symbol: String,

    /// SEPA originator's reference information, up to 35 characters.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub originators_reference_information: String,

    /// Payment note for the recipient, up to 140 characters.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub payment_note: String,

    /// Recipient bank accounts (at least one).
    #[serde(default)]
    pub bank_accounts: Vec<BankAccount>,

    /// Payment beneficiary.
    #[serde(default)]
    pub beneficiary: Beneficiary,

    // Standing order extension fields.
    /// Day the standing order pays in the chosen months.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub day: Day,

    /// Months the standing order pays in (bitmask).
    #[serde(default, skip_serializing_if = "Month::is_empty")]
    pub month: Month,

    /// Standing order periodicity code (`"d"`, `"w"`, `"b"`, `"m"`, `"B"`, `"q"`, `"s"`, `"a"`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub periodicity: String,

    /// Last payment date as `YYYYMMDD`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub last_date: String,

    // Direct debit extension fields.
    /// Direct debit scheme.
    #[serde(default, skip_serializing_if = "DirectDebitScheme::is_zero")]
    pub direct_debit_scheme: DirectDebitScheme,

    /// Direct debit type.
    #[serde(default, skip_serializing_if = "DirectDebitType::is_zero")]
    pub direct_debit_type: DirectDebitType,

    /// Direct debit variable symbol, up to 10 digits.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub dd_variable_symbol: String,

    /// Direct debit specific symbol, up to 10 digits.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub dd_specific_symbol: String,

    /// Direct debit originator's reference, up to 35 characters.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub dd_originators_reference_information: String,

    /// SEPA mandate identifier, up to 35 characters.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub mandate_id: String,

    /// SEPA creditor identifier, up to 35 characters.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub creditor_id: String,

    /// SEPA contract identifier, up to 35 characters.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub contract_id: String,

    /// Maximum direct debit amount.
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub max_amount: f64,

    /// Direct debit expiry date as `YYYYMMDD`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub valid_till_date: String,
}

/// Complete PAY by square document.
///
/// `@see 4.`
/// `@see Table 15`
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataModel {
    /// Optional invoice number or issuer identifier, up to 10 characters.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub invoice_id: String,

    /// One or more payment entries, preferred one first.
    #[serde(default)]
    pub payments: Vec<Payment>,
}

/// ISO 4217 currency code constants matching the TypeScript and Go
/// implementations.
#[allow(missing_docs)] // ISO 4217 code names are self-documenting
pub mod currency {
    pub const AED: &str = "AED";
    pub const AFN: &str = "AFN";
    pub const ALL: &str = "ALL";
    pub const AMD: &str = "AMD";
    pub const ANG: &str = "ANG";
    pub const AOA: &str = "AOA";
    pub const ARS: &str = "ARS";
    pub const AUD: &str = "AUD";
    pub const AWG: &str = "AWG";
    pub const AZN: &str = "AZN";
    pub const BAM: &str = "BAM";
    pub const BBD: &str = "BBD";
    pub const BDT: &str = "BDT";
    pub const BGN: &str = "BGN";
    pub const BHD: &str = "BHD";
    pub const BIF: &str = "BIF";
    pub const BMD: &str = "BMD";
    pub const BND: &str = "BND";
    pub const BOB: &str = "BOB";
    pub const BRL: &str = "BRL";
    pub const BSD: &str = "BSD";
    pub const BTN: &str = "BTN";
    pub const BWP: &str = "BWP";
    pub const BYN: &str = "BYN";
    pub const BZD: &str = "BZD";
    pub const CAD: &str = "CAD";
    pub const CDF: &str = "CDF";
    pub const CHF: &str = "CHF";
    pub const CLP: &str = "CLP";
    pub const CNY: &str = "CNY";
    pub const COP: &str = "COP";
    pub const CRC: &str = "CRC";
    pub const CUC: &str = "CUC";
    pub const CUP: &str = "CUP";
    pub const CVE: &str = "CVE";
    pub const CZK: &str = "CZK";
    pub const DJF: &str = "DJF";
    pub const DKK: &str = "DKK";
    pub const DOP: &str = "DOP";
    pub const DZD: &str = "DZD";
    pub const EGP: &str = "EGP";
    pub const ERN: &str = "ERN";
    pub const ETB: &str = "ETB";
    pub const EUR: &str = "EUR";
    pub const FJD: &str = "FJD";
    pub const FKP: &str = "FKP";
    pub const GBP: &str = "GBP";
    pub const GEL: &str = "GEL";
    pub const GHS: &str = "GHS";
    pub const GIP: &str = "GIP";
    pub const GMD: &str = "GMD";
    pub const GNF: &str = "GNF";
    pub const GTQ: &str = "GTQ";
    pub const GYD: &str = "GYD";
    pub const HKD: &str = "HKD";
    pub const HNL: &str = "HNL";
    pub const HRK: &str = "HRK";
    pub const HTG: &str = "HTG";
    pub const HUF: &str = "HUF";
    pub const IDR: &str = "IDR";
    pub const ILS: &str = "ILS";
    pub const INR: &str = "INR";
    pub const IQD: &str = "IQD";
    pub const IRR: &str = "IRR";
    pub const ISK: &str = "ISK";
    pub const JMD: &str = "JMD";
    pub const JOD: &str = "JOD";
    pub const JPY: &str = "JPY";
    pub const KES: &str = "KES";
    pub const KGS: &str = "KGS";
    pub const KHR: &str = "KHR";
    pub const KMF: &str = "KMF";
    pub const KPW: &str = "KPW";
    pub const KRW: &str = "KRW";
    pub const KWD: &str = "KWD";
    pub const KYD: &str = "KYD";
    pub const KZT: &str = "KZT";
    pub const LAK: &str = "LAK";
    pub const LBP: &str = "LBP";
    pub const LKR: &str = "LKR";
    pub const LRD: &str = "LRD";
    pub const LSL: &str = "LSL";
    pub const LYD: &str = "LYD";
    pub const MAD: &str = "MAD";
    pub const MDL: &str = "MDL";
    pub const MGA: &str = "MGA";
    pub const MKD: &str = "MKD";
    pub const MMK: &str = "MMK";
    pub const MNT: &str = "MNT";
    pub const MOP: &str = "MOP";
    pub const MRU: &str = "MRU";
    pub const MUR: &str = "MUR";
    pub const MVR: &str = "MVR";
    pub const MWK: &str = "MWK";
    pub const MXN: &str = "MXN";
    pub const MYR: &str = "MYR";
    pub const MZN: &str = "MZN";
    pub const NAD: &str = "NAD";
    pub const NGN: &str = "NGN";
    pub const NIO: &str = "NIO";
    pub const NOK: &str = "NOK";
    pub const NPR: &str = "NPR";
    pub const NZD: &str = "NZD";
    pub const OMR: &str = "OMR";
    pub const PAB: &str = "PAB";
    pub const PEN: &str = "PEN";
    pub const PGK: &str = "PGK";
    pub const PHP: &str = "PHP";
    pub const PKR: &str = "PKR";
    pub const PLN: &str = "PLN";
    pub const PYG: &str = "PYG";
    pub const QAR: &str = "QAR";
    pub const RON: &str = "RON";
    pub const RSD: &str = "RSD";
    pub const RUB: &str = "RUB";
    pub const RWF: &str = "RWF";
    pub const SAR: &str = "SAR";
    pub const SBD: &str = "SBD";
    pub const SCR: &str = "SCR";
    pub const SDG: &str = "SDG";
    pub const SEK: &str = "SEK";
    pub const SGD: &str = "SGD";
    pub const SHP: &str = "SHP";
    pub const SLL: &str = "SLL";
    pub const SOS: &str = "SOS";
    pub const SRD: &str = "SRD";
    pub const SSP: &str = "SSP";
    pub const STN: &str = "STN";
    pub const SVC: &str = "SVC";
    pub const SYP: &str = "SYP";
    pub const SZL: &str = "SZL";
    pub const THB: &str = "THB";
    pub const TJS: &str = "TJS";
    pub const TMT: &str = "TMT";
    pub const TND: &str = "TND";
    pub const TOP: &str = "TOP";
    pub const TRY: &str = "TRY";
    pub const TTD: &str = "TTD";
    pub const TWD: &str = "TWD";
    pub const TZS: &str = "TZS";
    pub const UAH: &str = "UAH";
    pub const UGX: &str = "UGX";
    pub const USD: &str = "USD";
    pub const UYU: &str = "UYU";
    pub const UZS: &str = "UZS";
    pub const VES: &str = "VES";
    pub const VND: &str = "VND";
    pub const VUV: &str = "VUV";
    pub const WST: &str = "WST";
    pub const XAF: &str = "XAF";
    pub const XCD: &str = "XCD";
    pub const XOF: &str = "XOF";
    pub const XPF: &str = "XPF";
    pub const YER: &str = "YER";
    pub const ZAR: &str = "ZAR";
    pub const ZMW: &str = "ZMW";
    pub const ZWL: &str = "ZWL";
}
