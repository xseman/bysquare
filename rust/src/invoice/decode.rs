//! Invoice by square QR decoding and deserialization.

use crate::errors::Result;
use crate::field;
use crate::header::decode_envelope;
use crate::invoice::types::{
    Contact, CustomerParty, DataModel, InvoiceDocumentType, MonetarySummary, Party, PaymentMean,
    PostalAddress, SingleInvoiceLine, SupplierParty, TaxCategorySummary,
};

/// Parses the tab-separated Invoice by square payload into a [`DataModel`].
pub(crate) fn deserialize(tab_string: &str, document_type: InvoiceDocumentType) -> DataModel {
    let data: Vec<&str> = tab_string.split('\t').collect();
    let mut i = 0;

    let mut next = || -> &str {
        if i < data.len() {
            let value = data[i];
            i += 1;

            value
        } else {
            i += 1;

            ""
        }
    };

    // Core fields (9)
    let invoice_id = next().to_owned();
    let issue_date = next().to_owned();
    let tax_point_date = next().to_owned();
    let order_id = next().to_owned();
    let delivery_note_id = next().to_owned();
    let local_currency_code = next().to_owned();
    let foreign_currency_code = next().to_owned();
    let curr_rate = field::parse_float(next());
    let reference_curr_rate = field::parse_float(next());

    // Supplier party (13 fields)
    let supplier_party_name = next().to_owned();
    let supplier_company_tax_id = next().to_owned();
    let supplier_company_vat_id = next().to_owned();
    let supplier_company_register_id = next().to_owned();

    let postal_address = PostalAddress {
        street_name: next().to_owned(),
        building_number: next().to_owned(),
        city_name: next().to_owned(),
        postal_zone: next().to_owned(),
        state: next().to_owned(),
        country: next().to_owned(),
    };

    let contact_name = next().to_owned();
    let contact_telephone = next().to_owned();
    let contact_email = next().to_owned();
    let contact =
        if !contact_name.is_empty() || !contact_telephone.is_empty() || !contact_email.is_empty() {
            Some(Contact {
                name: contact_name,
                telephone: contact_telephone,
                email: contact_email,
            })
        } else {
            None
        };

    let supplier_party = SupplierParty {
        party: Party {
            party_name: supplier_party_name,
            company_tax_id: supplier_company_tax_id,
            company_vat_id: supplier_company_vat_id,
            company_register_id: supplier_company_register_id,
        },
        postal_address,
        contact,
    };

    // Customer party (5 fields)
    let customer_party = CustomerParty {
        party: Party {
            party_name: next().to_owned(),
            company_tax_id: next().to_owned(),
            company_vat_id: next().to_owned(),
            company_register_id: next().to_owned(),
        },
        party_identification: next().to_owned(),
    };

    // Invoice detail
    let num_lines = field::parse_number(next());
    let number_of_invoice_lines = (num_lines > 0).then_some(num_lines);
    let invoice_description = next().to_owned();

    // Single invoice line (7 fields)
    let line_order_id = next().to_owned();
    let line_delivery_note_id = next().to_owned();
    let line_item_name = next().to_owned();
    let line_item_ean_code = next().to_owned();
    let line_period_from = next().to_owned();
    let line_period_to = next().to_owned();
    let line_quantity = field::parse_float(next());

    let has_single_line = !line_order_id.is_empty()
        || !line_delivery_note_id.is_empty()
        || !line_item_name.is_empty()
        || !line_item_ean_code.is_empty()
        || !line_period_from.is_empty()
        || !line_period_to.is_empty()
        || line_quantity != 0.0;

    let single_invoice_line = has_single_line.then_some(SingleInvoiceLine {
        order_line_id: line_order_id,
        delivery_note_line_id: line_delivery_note_id,
        item_name: line_item_name,
        item_ean_code: line_item_ean_code,
        period_from_date: line_period_from,
        period_to_date: line_period_to,
        invoiced_quantity: line_quantity,
    });

    // Tax category summaries
    let tax_count = field::decode_count(next(), data.len());
    let mut tax_category_summaries = Vec::with_capacity(tax_count);

    for _ in 0..tax_count {
        tax_category_summaries.push(TaxCategorySummary {
            classified_tax_category: field::parse_float(next()),
            tax_exclusive_amount: field::parse_float(next()),
            tax_amount: field::parse_float(next()),
            already_claimed_tax_exclusive_amount: field::parse_float(next()),
            already_claimed_tax_amount: field::parse_float(next()),
        });
    }

    // Monetary summary (2 fields)
    let monetary_summary = MonetarySummary {
        payable_rounding_amount: field::parse_float(next()),
        paid_deposits_amount: field::parse_float(next()),
    };

    // Payment means bitmask
    let payment_means = PaymentMean(field::parse_number(next()) as u8);

    DataModel {
        document_type,
        invoice_id,
        issue_date,
        tax_point_date,
        order_id,
        delivery_note_id,
        local_currency_code,
        foreign_currency_code,
        curr_rate,
        reference_curr_rate,
        supplier_party,
        customer_party,
        number_of_invoice_lines,
        invoice_description,
        single_invoice_line,
        tax_category_summaries,
        monetary_summary,
        payment_means,
    }
}

/// Decodes a Base32Hex Invoice by square QR string into a [`DataModel`].
///
/// The header must carry `bysquare_type == 0x01`.
///
/// `@see 3.16.`
pub fn decode(qr: &str) -> Result<DataModel> {
    let (header_data, decoded) = decode_envelope(qr, 0x01, "Invoice")?;

    Ok(deserialize(
        &decoded,
        InvoiceDocumentType(header_data.document_type),
    ))
}
