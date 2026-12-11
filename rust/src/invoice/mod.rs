//! Invoice by square (`bysquareType = 0x01`) encoding, decoding, and validation.

mod decode;
mod encode;
mod types;
mod validations;

pub use decode::decode;
pub use encode::{EncodeOptions, encode, encode_with_options};
pub use types::{
    Contact, CustomerParty, DataModel, InvoiceDocumentType, MonetarySummary, Party, PaymentMean,
    PostalAddress, SingleInvoiceLine, SupplierParty, TaxCategorySummary,
};
pub use validations::validate_data_model;

#[cfg(test)]
pub(crate) use decode::deserialize;
#[cfg(test)]
pub(crate) use encode::serialize;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserialize_caps_tax_count() {
        let payload = format!("{}99999999", "\t".repeat(36));

        let model = deserialize(&payload, InvoiceDocumentType::INVOICE);

        assert!(model.tax_category_summaries.len() <= 37);
    }

    #[test]
    fn deserialize_fractional_tax_count_is_zero() {
        let payload = format!("{}1.5", "\t".repeat(36));

        let model = deserialize(&payload, InvoiceDocumentType::INVOICE);

        assert_eq!(model.tax_category_summaries.len(), 0);
    }

    #[test]
    fn serialize_matches_expected_field_count() {
        let model = DataModel {
            document_type: InvoiceDocumentType::INVOICE,
            invoice_id: "FV2024001".to_owned(),
            issue_date: "20240115".to_owned(),
            local_currency_code: "EUR".to_owned(),
            supplier_party: SupplierParty {
                party: Party {
                    party_name: "Supplier s.r.o.".to_owned(),
                    company_tax_id: "2020123456".to_owned(),
                    company_vat_id: "SK2020123456".to_owned(),
                    company_register_id: "36000000".to_owned(),
                },
                postal_address: PostalAddress {
                    street_name: "Hlavna".to_owned(),
                    building_number: "1".to_owned(),
                    city_name: "Bratislava".to_owned(),
                    postal_zone: "81101".to_owned(),
                    state: String::new(),
                    country: "SVK".to_owned(),
                },
                contact: None,
            },
            customer_party: CustomerParty {
                party: Party {
                    party_name: "Customer a.s.".to_owned(),
                    ..Party::default()
                },
                party_identification: String::new(),
            },
            number_of_invoice_lines: Some(3),
            tax_category_summaries: vec![TaxCategorySummary {
                classified_tax_category: 0.2,
                tax_exclusive_amount: 100.0,
                tax_amount: 20.0,
                ..TaxCategorySummary::default()
            }],
            ..DataModel::default()
        };

        let raw = serialize(&model);
        let back = deserialize(&raw, InvoiceDocumentType::INVOICE);

        assert_eq!(raw.split('\t').count(), 45);
        assert_eq!(back, model);
    }
}
