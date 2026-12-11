//! Invoice by square serialization and QR encoding.

use crate::errors::Result;
use crate::field;
use crate::header::encode_envelope;
use crate::invoice::types::DataModel;
use crate::invoice::validations::validate_data_model;
use crate::types::Version;

/// Options controlling [`encode_with_options`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodeOptions {
    /// Validate the model before encoding.
    pub validate: bool,
    /// BySquare specification version written to the header (default `1.0.0`).
    pub version: Version,
}

impl Default for EncodeOptions {
    fn default() -> Self {
        Self {
            validate: true,
            version: Version::V1_0_0,
        }
    }
}

/// Serializes `data` into the tab-separated Invoice by square payload
/// (`40 + N * 5` fields).
pub(crate) fn serialize(data: &DataModel) -> String {
    let mut fields = Vec::with_capacity(64);

    // Core fields (9)
    fields.push(field::sanitize(&data.invoice_id));
    fields.push(field::sanitize(&data.issue_date));
    fields.push(field::sanitize(&data.tax_point_date));
    fields.push(field::sanitize(&data.order_id));
    fields.push(field::sanitize(&data.delivery_note_id));
    fields.push(field::sanitize(&data.local_currency_code));
    fields.push(field::sanitize(&data.foreign_currency_code));
    fields.push(field::format_float(data.curr_rate));
    fields.push(field::format_float(data.reference_curr_rate));

    // Supplier party (13 fields)
    let sp = &data.supplier_party;
    fields.push(field::sanitize(&sp.party.party_name));
    fields.push(field::sanitize(&sp.party.company_tax_id));
    fields.push(field::sanitize(&sp.party.company_vat_id));
    fields.push(field::sanitize(&sp.party.company_register_id));

    let pa = &sp.postal_address;
    fields.push(field::sanitize(&pa.street_name));
    fields.push(field::sanitize(&pa.building_number));
    fields.push(field::sanitize(&pa.city_name));
    fields.push(field::sanitize(&pa.postal_zone));
    fields.push(field::sanitize(&pa.state));
    fields.push(field::sanitize(&pa.country));

    if let Some(contact) = &sp.contact {
        fields.push(field::sanitize(&contact.name));
        fields.push(field::sanitize(&contact.telephone));
        fields.push(field::sanitize(&contact.email));
    } else {
        fields.push(String::new());
        fields.push(String::new());
        fields.push(String::new());
    }

    // Customer party (5 fields)
    let cp = &data.customer_party;
    fields.push(field::sanitize(&cp.party.party_name));
    fields.push(field::sanitize(&cp.party.company_tax_id));
    fields.push(field::sanitize(&cp.party.company_vat_id));
    fields.push(field::sanitize(&cp.party.company_register_id));
    fields.push(field::sanitize(&cp.party_identification));

    // Invoice detail
    if let Some(num_lines) = data.number_of_invoice_lines {
        fields.push(num_lines.to_string());
    } else {
        fields.push(String::new());
    }

    fields.push(field::sanitize(&data.invoice_description));

    // Single invoice line (7 fields)
    if let Some(line) = &data.single_invoice_line {
        fields.push(field::sanitize(&line.order_line_id));
        fields.push(field::sanitize(&line.delivery_note_line_id));
        fields.push(field::sanitize(&line.item_name));
        fields.push(field::sanitize(&line.item_ean_code));
        fields.push(field::sanitize(&line.period_from_date));
        fields.push(field::sanitize(&line.period_to_date));
        fields.push(field::format_float(line.invoiced_quantity));
    } else {
        for _ in 0..7 {
            fields.push(String::new());
        }
    }

    // Tax category summaries
    fields.push(data.tax_category_summaries.len().to_string());

    for tcs in &data.tax_category_summaries {
        fields.push(field::format_float_required(tcs.classified_tax_category));
        fields.push(field::format_float_required(tcs.tax_exclusive_amount));
        fields.push(field::format_float_required(tcs.tax_amount));
        fields.push(field::format_float(
            tcs.already_claimed_tax_exclusive_amount,
        ));
        fields.push(field::format_float(tcs.already_claimed_tax_amount));
    }

    // Monetary summary (2 fields)
    fields.push(field::format_float(
        data.monetary_summary.payable_rounding_amount,
    ));
    fields.push(field::format_float(
        data.monetary_summary.paid_deposits_amount,
    ));

    // Payment means bitmask
    if data.payment_means.0 != 0 {
        fields.push(data.payment_means.0.to_string());
    } else {
        fields.push(String::new());
    }

    fields.join("\t")
}

/// Encodes `model` into an Invoice by square QR string using default options
/// (`validate = true`, `version = Version::V1_0_0`).
///
/// # Examples
///
/// ```
/// use bysquare::invoice::{
///     self, CustomerParty, DataModel, InvoiceDocumentType, Party, PostalAddress, SupplierParty,
///     TaxCategorySummary,
/// };
///
/// let model = DataModel {
///     document_type: InvoiceDocumentType::INVOICE,
///     invoice_id: "INV-2025-001".to_owned(),
///     issue_date: "20250101".to_owned(),
///     local_currency_code: "EUR".to_owned(),
///     supplier_party: SupplierParty {
///         party: Party {
///             party_name: "Supplier s.r.o.".to_owned(),
///             ..Party::default()
///         },
///         postal_address: PostalAddress {
///             street_name: "Main Street 1".to_owned(),
///             city_name: "Bratislava".to_owned(),
///             postal_zone: "81101".to_owned(),
///             country: "SVK".to_owned(),
///             ..PostalAddress::default()
///         },
///         contact: None,
///     },
///     customer_party: CustomerParty {
///         party: Party {
///             party_name: "Customer a.s.".to_owned(),
///             ..Party::default()
///         },
///         ..CustomerParty::default()
///     },
///     number_of_invoice_lines: Some(1),
///     tax_category_summaries: vec![TaxCategorySummary {
///         classified_tax_category: 0.2,
///         tax_exclusive_amount: 100.0,
///         tax_amount: 20.0,
///         ..TaxCategorySummary::default()
///     }],
///     ..DataModel::default()
/// };
///
/// let qr = invoice::encode(&model)?;
/// let decoded = invoice::decode(&qr)?;
/// assert_eq!(decoded.invoice_id, "INV-2025-001");
/// # Ok::<(), bysquare::Error>(())
/// ```
///
/// `@see 3.16.`
pub fn encode(model: &DataModel) -> Result<String> {
    encode_with_options(model, EncodeOptions::default())
}

/// Encodes `model` into an Invoice by square QR string using explicit
/// [`EncodeOptions`].
///
/// `@see 3.16.`
pub fn encode_with_options(model: &DataModel, options: EncodeOptions) -> Result<String> {
    if options.validate {
        validate_data_model(model)?;
    }

    let payload_tabbed = serialize(model);

    encode_envelope(
        &payload_tabbed,
        0x01,
        options.version,
        model.document_type.0,
    )
}
