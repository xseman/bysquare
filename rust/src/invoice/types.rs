//! Data types and constants for Invoice by square.

use std::ops::{BitOr, BitOrAssign};

use serde::{Deserialize, Serialize};

use crate::field::is_zero_f64;

/// Invoice document subtype within `bysquareType = 0x01`.
///
/// `@see Appendix A`
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct InvoiceDocumentType(pub u8);

impl InvoiceDocumentType {
    /// Standard invoice (`0x00`).
    pub const INVOICE: Self = Self(0x00);
    /// Proforma invoice (`0x01`).
    pub const PROFORMA_INVOICE: Self = Self(0x01);
    /// Credit note (`0x02`).
    pub const CREDIT_NOTE: Self = Self(0x02);
    /// Debit note (`0x03`).
    pub const DEBIT_NOTE: Self = Self(0x03);
    /// Advance invoice (`0x04`).
    pub const ADVANCE_INVOICE: Self = Self(0x04);
}

/// Accepted payment means as bitmask values, combined with bitwise OR.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PaymentMean(pub u8);

impl PaymentMean {
    /// Bank/money transfer (`1 << 0`).
    pub const MONEY_TRANSFER: Self = Self(0b000_0001);
    /// Cash (`1 << 1`).
    pub const CASH: Self = Self(0b000_0010);
    /// Cash on delivery (`1 << 2`).
    pub const CASH_ON_DELIVERY: Self = Self(0b000_0100);
    /// Credit card (`1 << 3`).
    pub const CREDIT_CARD: Self = Self(0b000_1000);
    /// Advance payment (`1 << 4`).
    pub const ADVANCE: Self = Self(0b001_0000);
    /// Mutual offset (`1 << 5`).
    pub const MUTUAL_OFFSET: Self = Self(0b010_0000);
    /// Other payment mean (`1 << 6`).
    pub const OTHER: Self = Self(0b100_0000);

    /// Returns `true` when no payment means are set.
    #[allow(clippy::trivially_copy_pass_by_ref)] // serde skip_serializing_if requires &T
    pub fn is_empty(&self) -> bool {
        self.0 == 0
    }
}

impl BitOr for PaymentMean {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for PaymentMean {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

/// Contact details for a supplier party.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Contact {
    /// Contact person name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Telephone number.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub telephone: String,
    /// Email address.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub email: String,
}

/// Postal address of a supplier party.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostalAddress {
    /// Street name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub street_name: String,
    /// Building number.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub building_number: String,
    /// City name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub city_name: String,
    /// Postal code / ZIP.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub postal_zone: String,
    /// State or region.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub state: String,
    /// Three-letter uppercase country code (for example, `"SVK"`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub country: String,
}

/// Business party identification shared by supplier and customer.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Party {
    /// Legal name of the party.
    #[serde(default)]
    pub party_name: String,
    /// Tax identification number (DIČ).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub company_tax_id: String,
    /// VAT identification number (IČ DPH).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub company_vat_id: String,
    /// Business register identifier (IČO).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub company_register_id: String,
}

/// Invoice supplier party with postal address and optional contact.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplierParty {
    /// Base party fields.
    #[serde(flatten)]
    pub party: Party,
    /// Supplier postal address.
    #[serde(default)]
    pub postal_address: PostalAddress,
    /// Optional contact details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact: Option<Contact>,
}

/// Invoice customer party with optional customer identifier.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerParty {
    /// Base party fields.
    #[serde(flatten)]
    pub party: Party,
    /// Optional customer identification code.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub party_identification: String,
}

/// Single line item of a one-line invoice.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SingleInvoiceLine {
    /// Order line identifier.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub order_line_id: String,
    /// Delivery note line identifier.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub delivery_note_line_id: String,
    /// Item name (mutually exclusive with `item_ean_code`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub item_name: String,
    /// Item EAN code (mutually exclusive with `item_name`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub item_ean_code: String,
    /// Start of the invoiced period (`YYYYMMDD`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub period_from_date: String,
    /// End of the invoiced period (`YYYYMMDD`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub period_to_date: String,
    /// Quantity invoiced.
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub invoiced_quantity: f64,
}

/// Tax category breakdown entry.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaxCategorySummary {
    /// Tax rate as a decimal in `[0.0, 1.0]` (for example, `0.2` for 20%).
    #[serde(default)]
    pub classified_tax_category: f64,
    /// Tax-exclusive base amount.
    #[serde(default)]
    pub tax_exclusive_amount: f64,
    /// Tax amount.
    #[serde(default)]
    pub tax_amount: f64,
    /// Already claimed tax-exclusive amount.
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub already_claimed_tax_exclusive_amount: f64,
    /// Already claimed tax amount.
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub already_claimed_tax_amount: f64,
}

/// Invoice monetary summary.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonetarySummary {
    /// Payable rounding adjustment.
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub payable_rounding_amount: f64,
    /// Paid deposits amount.
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub paid_deposits_amount: f64,
}

/// Complete Invoice by square data model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataModel {
    /// Document subtype (written into the header `documentType` nibble).
    #[serde(default)]
    pub document_type: InvoiceDocumentType,

    /// Invoice number (required).
    #[serde(default)]
    pub invoice_id: String,

    /// Issue date as `YYYYMMDD` (required).
    #[serde(default)]
    pub issue_date: String,

    /// Tax point date as `YYYYMMDD`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tax_point_date: String,

    /// Order identifier.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub order_id: String,

    /// Delivery note identifier.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub delivery_note_id: String,

    /// Three-letter ISO 4217 local currency code (required).
    #[serde(default)]
    pub local_currency_code: String,

    /// Optional foreign currency code (must be set together with `curr_rate`
    /// and `reference_curr_rate`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub foreign_currency_code: String,

    /// Foreign currency exchange rate.
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub curr_rate: f64,

    /// Reference currency rate.
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub reference_curr_rate: f64,

    /// Supplier party.
    #[serde(default)]
    pub supplier_party: SupplierParty,

    /// Customer party.
    #[serde(default)]
    pub customer_party: CustomerParty,

    /// Number of invoice lines (mutually exclusive with `single_invoice_line`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number_of_invoice_lines: Option<i64>,

    /// Optional invoice description.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub invoice_description: String,

    /// Single invoice line (mutually exclusive with `number_of_invoice_lines`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub single_invoice_line: Option<SingleInvoiceLine>,

    /// Tax category summaries (at least one required).
    #[serde(default)]
    pub tax_category_summaries: Vec<TaxCategorySummary>,

    /// Monetary summary.
    #[serde(default)]
    pub monetary_summary: MonetarySummary,

    /// Accepted payment means bitmask.
    #[serde(default, skip_serializing_if = "PaymentMean::is_empty")]
    pub payment_means: PaymentMean,
}
