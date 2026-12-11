//! Invoice by square golden fixture, validation, and round-trip tests.

use bysquare::invoice::{
    self, Contact, CustomerParty, DataModel, InvoiceDocumentType, MonetarySummary, Party,
    PaymentMean, PostalAddress, SingleInvoiceLine, SupplierParty, TaxCategorySummary,
    validate_data_model,
};
use bysquare::{DecodeError, Error, ValidationError, decode_base32hex, encode_base32hex};

const FORSYS_INVOICE_ENCODED: &str = "200180806I611JMHJL33BT4VB565SUTB108DFEOVDB5GL3VU6C1ALGC208QS9BJA8GRIAOK44IH6JGNH40V0NDM7AGKEUO6BCLOTVQJ8NBGRFAGD1M7BH5LO6TORMBCP1EIE7LD22UAKUCM207GT21MG2V09JTGHOIGLN62OABJV5PI6B72V69ION5SCQ38BCFNEQFTDMSLHF62IPOE8LJB9SU4ITV2U07FKCDH30RDN18UPAS69SRU95OF4SC7E14NGEUD7KKUH15VM4P6E1GQH25I1GDSRF5C8DGHQIGB340N6SN2UJUJ7R2D9IJBI4V50IKPT";

fn sample_invoice() -> DataModel {
    DataModel {
        document_type: InvoiceDocumentType::INVOICE,
        invoice_id: "INV-2024-001".to_owned(),
        issue_date: "20240115".to_owned(),
        tax_point_date: "20240115".to_owned(),
        order_id: "ORD-123".to_owned(),
        delivery_note_id: "DN-456".to_owned(),
        local_currency_code: "EUR".to_owned(),
        foreign_currency_code: "USD".to_owned(),
        curr_rate: 1.1,
        reference_curr_rate: 1.0,
        supplier_party: SupplierParty {
            party: Party {
                party_name: "Dodavatel s.r.o.".to_owned(),
                company_tax_id: "1234567890".to_owned(),
                company_vat_id: "SK1234567890".to_owned(),
                company_register_id: "OR-12345".to_owned(),
            },
            postal_address: PostalAddress {
                street_name: "Hlavna".to_owned(),
                building_number: "1".to_owned(),
                city_name: "Bratislava".to_owned(),
                postal_zone: "81101".to_owned(),
                state: "SK".to_owned(),
                country: "SVK".to_owned(),
            },
            contact: Some(Contact {
                name: "Jan Novak".to_owned(),
                telephone: "+421900123456".to_owned(),
                email: "jan@example.com".to_owned(),
            }),
        },
        customer_party: CustomerParty {
            party: Party {
                party_name: "Odberatel a.s.".to_owned(),
                company_tax_id: "9876543210".to_owned(),
                company_vat_id: "SK9876543210".to_owned(),
                company_register_id: "OR-67890".to_owned(),
            },
            party_identification: "CUST-001".to_owned(),
        },
        number_of_invoice_lines: Some(3),
        invoice_description: "Monthly services".to_owned(),
        single_invoice_line: None,
        tax_category_summaries: vec![TaxCategorySummary {
            classified_tax_category: 0.2,
            tax_exclusive_amount: 1_000.0,
            tax_amount: 200.0,
            already_claimed_tax_exclusive_amount: 100.0,
            already_claimed_tax_amount: 20.0,
        }],
        monetary_summary: MonetarySummary {
            payable_rounding_amount: 0.01,
            paid_deposits_amount: 50.0,
        },
        payment_means: PaymentMean::MONEY_TRANSFER | PaymentMean::CREDIT_CARD,
    }
}

fn assert_validation_path(model: &DataModel, expected_path: &str) {
    let err = validate_data_model(model).unwrap_err();

    let Error::Validation(ValidationError { path, .. }) = err else {
        panic!("expected ValidationError at {expected_path}, got {err:?}");
    };
    assert_eq!(path, expected_path);
}

#[test]
fn decode_forsys_golden_invoice() {
    let decoded = invoice::decode(FORSYS_INVOICE_ENCODED).unwrap();
    let decoded_lower = invoice::decode(&FORSYS_INVOICE_ENCODED.to_ascii_lowercase()).unwrap();

    assert_eq!(decoded.document_type, InvoiceDocumentType::INVOICE);
    assert_eq!(decoded.invoice_id, "201300001");
    assert_eq!(decoded.issue_date, "20130227");
    assert_eq!(decoded.tax_point_date, "20130227");
    assert_eq!(decoded.local_currency_code, "EUR");
    assert_eq!(decoded.supplier_party.party.party_name, "Forsys a. s.");
    assert_eq!(decoded.supplier_party.party.company_tax_id, "2022683003");
    assert_eq!(decoded.supplier_party.postal_address.street_name, "Zochova");
    assert_eq!(decoded.supplier_party.postal_address.country, "SVK");
    assert_eq!(
        decoded
            .supplier_party
            .contact
            .as_ref()
            .map(|c| c.email.as_str()),
        Some("info@bysquare.com")
    );
    assert_eq!(
        decoded.customer_party.party.party_name,
        "Slovensk\u{00e1} bankov\u{00e1} asoci\u{00e1}cia"
    );
    assert_eq!(
        decoded
            .single_invoice_line
            .as_ref()
            .map(|l| l.item_name.as_str()),
        Some("Vzorov\u{00e1} fakt\u{00fa}ra pre \u{0161}tandard by square")
    );
    assert_eq!(
        decoded
            .single_invoice_line
            .as_ref()
            .map(|l| l.invoiced_quantity),
        Some(1.0)
    );
    assert_eq!(decoded.tax_category_summaries.len(), 1);
    assert_eq!(
        decoded.tax_category_summaries[0].classified_tax_category,
        0.2
    );
    assert_eq!(decoded.tax_category_summaries[0].tax_exclusive_amount, 1.0);
    assert_eq!(decoded.tax_category_summaries[0].tax_amount, 0.2);
    assert_eq!(decoded.payment_means, PaymentMean::MONEY_TRANSFER);
    assert_eq!(decoded_lower, decoded);
}

#[test]
fn round_trip_all_document_types_and_single_line() {
    for doc_type in [
        InvoiceDocumentType::INVOICE,
        InvoiceDocumentType::PROFORMA_INVOICE,
        InvoiceDocumentType::CREDIT_NOTE,
        InvoiceDocumentType::DEBIT_NOTE,
        InvoiceDocumentType::ADVANCE_INVOICE,
    ] {
        let mut model = sample_invoice();
        model.document_type = doc_type;

        let encoded = invoice::encode(&model).unwrap();
        let decoded = invoice::decode(&encoded).unwrap();

        assert_eq!(decoded, model);
    }

    let mut single_line = sample_invoice();
    single_line.number_of_invoice_lines = None;
    single_line.single_invoice_line = Some(SingleInvoiceLine {
        order_line_id: "OL1".to_owned(),
        delivery_note_line_id: "DNL1".to_owned(),
        item_name: "Service XYZ".to_owned(),
        item_ean_code: String::new(),
        period_from_date: "20240101".to_owned(),
        period_to_date: "20240131".to_owned(),
        invoiced_quantity: 10.0,
    });

    let encoded = invoice::encode(&single_line).unwrap();
    let decoded = invoice::decode(&encoded).unwrap();

    assert_eq!(decoded, single_line);
}

#[test]
fn decode_errors_on_header_length_and_crc_tampering() {
    let mut zero_len = decode_base32hex(FORSYS_INVOICE_ENCODED, true).unwrap();
    zero_len[2] = 0x00;
    zero_len[3] = 0x00;

    let err = invoice::decode(&encode_base32hex(&zero_len, false)).unwrap_err();

    assert!(matches!(err, Error::Decode(DecodeError { .. })));

    let mut huge_len = decode_base32hex(FORSYS_INVOICE_ENCODED, true).unwrap();
    huge_len[2] = 0xFF;
    huge_len[3] = 0xFF;

    let err = invoice::decode(&encode_base32hex(&huge_len, false)).unwrap_err();

    assert!(matches!(err, Error::Decode(DecodeError { .. })));

    // Truncated payload length triggers CRC32 mismatch
    let mut trunc_len = decode_base32hex(FORSYS_INVOICE_ENCODED, true).unwrap();
    trunc_len[2] = 0x20;
    trunc_len[3] = 0x00;

    let err = invoice::decode(&encode_base32hex(&trunc_len, false)).unwrap_err();

    let Error::Decode(DecodeError {
        message,
        extensions,
    }) = err
    else {
        panic!("expected DecodeError, got {err:?}");
    };
    assert_eq!(message, "CRC32 checksum mismatch");
    assert!(extensions.contains_key("stored"));
    assert!(extensions.contains_key("computed"));

    // PAY QR fed into invoice decoder
    let pay_qr = "0804O0002G0L2UES834BQT9SQJQA9M5QGN1AHN4VO0KB6MVM9RPGR6APCGPRILE5PJ8VTQ52RPSLT6TCJVVC4BMR03J4998N393G7940TB936AFDVVVQCKA000";

    let err = invoice::decode(pay_qr).unwrap_err();

    let Error::Decode(DecodeError { message, .. }) = err else {
        panic!("expected DecodeError, got {err:?}");
    };
    assert_eq!(message, "Expected bysquareType 1 (Invoice), got 0");
}

#[test]
fn validation_rules() {
    let mut m = sample_invoice();
    m.document_type = InvoiceDocumentType(5);
    assert_validation_path(&m, "documentType");

    let mut m = sample_invoice();
    m.invoice_id.clear();
    assert_validation_path(&m, "invoiceId");

    let mut m = sample_invoice();
    m.issue_date = "20230229".to_owned();
    assert_validation_path(&m, "issueDate");

    let mut m = sample_invoice();
    m.tax_point_date = "20240431".to_owned();
    assert_validation_path(&m, "taxPointDate");

    let mut m = sample_invoice();
    m.local_currency_code = "eur".to_owned();
    assert_validation_path(&m, "localCurrencyCode");

    let mut m = sample_invoice();
    m.foreign_currency_code = "USD".to_owned();
    m.curr_rate = 0.0;
    assert_validation_path(&m, "foreignCurrencyCode");

    let mut m = sample_invoice();
    m.curr_rate = f64::NAN;
    assert_validation_path(&m, "currRate");

    let mut m = sample_invoice();
    m.reference_curr_rate = f64::INFINITY;
    assert_validation_path(&m, "referenceCurrRate");

    let mut m = sample_invoice();
    m.supplier_party.party.party_name.clear();
    assert_validation_path(&m, "supplierParty.partyName");

    let mut m = sample_invoice();
    m.supplier_party.postal_address.country = "sk".to_owned();
    assert_validation_path(&m, "supplierParty.postalAddress.country");

    let mut m = sample_invoice();
    m.customer_party.party.party_name.clear();
    assert_validation_path(&m, "customerParty.partyName");

    // Both line count and single line set
    let mut m = sample_invoice();
    m.single_invoice_line = Some(SingleInvoiceLine {
        item_name: "Item".to_owned(),
        ..SingleInvoiceLine::default()
    });
    assert_validation_path(&m, "numberOfInvoiceLines");

    // Neither line count nor single line set
    let mut m = sample_invoice();
    m.number_of_invoice_lines = None;
    assert_validation_path(&m, "numberOfInvoiceLines");

    // Non-positive line count
    let mut m = sample_invoice();
    m.number_of_invoice_lines = Some(0);
    assert_validation_path(&m, "numberOfInvoiceLines");

    // Single line: both itemName and itemEanCode set
    let mut m = sample_invoice();
    m.number_of_invoice_lines = None;
    m.single_invoice_line = Some(SingleInvoiceLine {
        item_name: "Item".to_owned(),
        item_ean_code: "1234567890123".to_owned(),
        ..SingleInvoiceLine::default()
    });
    assert_validation_path(&m, "singleInvoiceLine.itemName");

    // Single line: only itemEanCode is valid
    let mut m = sample_invoice();
    m.number_of_invoice_lines = None;
    m.single_invoice_line = Some(SingleInvoiceLine {
        item_ean_code: "1234567890123".to_owned(),
        ..SingleInvoiceLine::default()
    });
    validate_data_model(&m).unwrap();

    // Single line: partial period dates
    let mut m = sample_invoice();
    m.number_of_invoice_lines = None;
    m.single_invoice_line = Some(SingleInvoiceLine {
        item_name: "Item".to_owned(),
        period_from_date: "20240101".to_owned(),
        ..SingleInvoiceLine::default()
    });
    assert_validation_path(&m, "singleInvoiceLine.periodFromDate");

    // Single line: periodFromDate > periodToDate
    let mut m = sample_invoice();
    m.number_of_invoice_lines = None;
    m.single_invoice_line = Some(SingleInvoiceLine {
        item_name: "Item".to_owned(),
        period_from_date: "20240201".to_owned(),
        period_to_date: "20240101".to_owned(),
        ..SingleInvoiceLine::default()
    });
    assert_validation_path(&m, "singleInvoiceLine.periodFromDate");

    // Tax category summaries
    let mut m = sample_invoice();
    m.tax_category_summaries.clear();
    assert_validation_path(&m, "taxCategorySummaries");

    let mut m = sample_invoice();
    m.tax_category_summaries[0].classified_tax_category = 1.5;
    assert_validation_path(&m, "taxCategorySummaries[0].classifiedTaxCategory");

    let mut m = sample_invoice();
    m.tax_category_summaries[0].tax_amount = f64::NAN;
    assert_validation_path(&m, "taxCategorySummaries[0].taxAmount");

    let mut m = sample_invoice();
    m.monetary_summary.paid_deposits_amount = f64::NEG_INFINITY;
    assert_validation_path(&m, "monetarySummary.paidDepositsAmount");
}
