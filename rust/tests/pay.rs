//! PAY by square wire-format, golden fixture, validation, and round-trip tests.

use bysquare::pay::{
    self, BankAccount, Beneficiary, DataModel, DirectDebitScheme, DirectDebitType, EncodeOptions,
    Month, Payment, PaymentOptions, currency, periodicity, validate_data_model,
};
use bysquare::{
    DecodeError, Error, ExtensionValue, ValidationError, Version, decode_base32hex,
    decode_error_message, decode_header, encode_base32hex,
};

const VALID_PAYMENT_ORDER_GOLDEN: &str = "0804O0002G0L2UES834BQT9SQJQA9M5QGN1AHN4VO0KB6MVM9RPGR6APCGPRILE5PJ8VTQ52RPSLT6TCJVVC4BMR03J4998N393G7940TB936AFDVVVQCKA000";

fn sample_account() -> Vec<BankAccount> {
    vec![BankAccount {
        iban: "SK9611000000002918599669".to_owned(),
        bic: String::new(),
    }]
}

#[test]
fn wire_format_matches_typescript_and_go_golden_strings() {
    let cases = [
        (
            "valid payment order",
            DataModel {
                invoice_id: "test-001".to_owned(),
                payments: vec![Payment {
                    r#type: PaymentOptions::PAYMENT_ORDER,
                    amount: 100.0,
                    currency_code: currency::EUR.to_owned(),
                    bank_accounts: sample_account(),
                    variable_symbol: "123".to_owned(),
                    beneficiary: Beneficiary {
                        name: "John Doe".to_owned(),
                        ..Beneficiary::default()
                    },
                    ..Payment::default()
                }],
            },
            VALID_PAYMENT_ORDER_GOLDEN,
        ),
        (
            "minimal payment",
            DataModel {
                invoice_id: String::new(),
                payments: vec![Payment {
                    r#type: PaymentOptions::PAYMENT_ORDER,
                    currency_code: currency::EUR.to_owned(),
                    bank_accounts: sample_account(),
                    beneficiary: Beneficiary {
                        name: "John Doe".to_owned(),
                        ..Beneficiary::default()
                    },
                    ..Payment::default()
                }],
            },
            "0803S000AEA01HI09C61MD83RS9AB43FTIIREEV3NNEUCT780607SJAN6QP2FF7UIRV2H6CD38GPEJT12S3VQRCD950QLVVH9US00",
        ),
        (
            "standing order",
            DataModel {
                invoice_id: String::new(),
                payments: vec![Payment {
                    r#type: PaymentOptions::STANDING_ORDER,
                    amount: 50.0,
                    currency_code: currency::EUR.to_owned(),
                    bank_accounts: sample_account(),
                    beneficiary: Beneficiary {
                        name: "John Doe".to_owned(),
                        ..Beneficiary::default()
                    },
                    periodicity: periodicity::MONTHLY.to_owned(),
                    ..Payment::default()
                }],
            },
            "0804A0001OCO302A7G11HN9RBP2DAPNOO7UAQG0HJKVTEI505RED837A97NM5UPQ7UTO6ERAJV24HT0NB3BJGU863HGJ6IM5GEFAJA3NVVDTAK00",
        ),
        (
            "direct debit",
            DataModel {
                invoice_id: String::new(),
                payments: vec![Payment {
                    r#type: PaymentOptions::DIRECT_DEBIT,
                    amount: 75.0,
                    currency_code: currency::EUR.to_owned(),
                    bank_accounts: sample_account(),
                    beneficiary: Beneficiary {
                        name: "Test Creditor".to_owned(),
                        ..Beneficiary::default()
                    },
                    ..Payment::default()
                }],
            },
            "0804U0003QD95ADG9CCKJPH401ABOHCJB2L4IJMLT72O5782QKC041MPADFTQMRHR2UFH3M9QCK9Q158AEVGUT42OU8ITOARTV0THCDEJ6KRVVRM0O000",
        ),
    ];

    for (name, model, golden_qr) in cases {
        let encoded = pay::encode(&model).unwrap_or_else(|e| panic!("{name}: encode failed: {e}"));
        let decoded_from_golden =
            pay::decode(golden_qr).unwrap_or_else(|e| panic!("{name}: decode golden failed: {e}"));
        let decoded_from_rust =
            pay::decode(&encoded).unwrap_or_else(|e| panic!("{name}: decode rust failed: {e}"));

        assert_eq!(
            &encoded[..6],
            &golden_qr[..6],
            "{name}: header+length prefix mismatch"
        );
        assert_eq!(
            decoded_from_rust, decoded_from_golden,
            "{name}: round-trip mismatch"
        );
        assert_eq!(decoded_from_golden, model, "{name}: model mismatch");
    }
}

#[test]
fn decode_typescript_fixtures() {
    let cases = [
        (
            "0004I0006UC5LT8E21H3IC1K9R40P82GJL22NTU0586BBEOEKDMQSVUUBAOP1C0FFE14UJA1F1LJMV0FONE35J05TRC77FTIMV87NKNANNOFJB684000",
            Payment {
                r#type: PaymentOptions::PAYMENT_ORDER,
                amount: 25.30,
                currency_code: currency::EUR.to_owned(),
                bank_accounts: vec![BankAccount {
                    iban: "SK4523585719461382368397".to_owned(),
                    bic: String::new(),
                }],
                beneficiary: Beneficiary {
                    name: "John Doe".to_owned(),
                    ..Beneficiary::default()
                },
                ..Payment::default()
            },
        ),
        (
            "00054000DG4GL2L1JL66N01P4GCBG05KQEPULNMP9EB7MEE935VG4P4B1BDBN7MV4GU13R7DMGU9O93QEI2KQJLPTFFU7GJNP6QL0UADVHOQ3B0OP0OO5P4L58M918PG00",
            Payment {
                r#type: PaymentOptions::PAYMENT_ORDER,
                amount: 45.55,
                currency_code: currency::EUR.to_owned(),
                payment_note: "bendzín".to_owned(),
                bank_accounts: vec![BankAccount {
                    iban: "SK2738545237537948273958".to_owned(),
                    bic: String::new(),
                }],
                beneficiary: Beneficiary {
                    name: "Jane Doe".to_owned(),
                    ..Beneficiary::default()
                },
                ..Payment::default()
            },
        ),
    ];

    for (qr, want) in cases {
        let decoded = pay::decode(qr).unwrap();
        let decoded_lower = pay::decode(&qr.to_ascii_lowercase()).unwrap();

        assert_eq!(decoded.invoice_id, "2015001");
        assert_eq!(decoded.payments.len(), 1);
        assert_eq!(decoded.payments[0], want);
        assert_eq!(decoded_lower, decoded);
    }
}

#[test]
fn round_trip_full_multi_payment_document() {
    let model = DataModel {
        invoice_id: "INV-2025".to_owned(),
        payments: vec![
            Payment {
                r#type: PaymentOptions::PAYMENT_ORDER,
                amount: 123.45,
                currency_code: currency::EUR.to_owned(),
                payment_due_date: "20251231".to_owned(),
                variable_symbol: "20250001".to_owned(),
                constant_symbol: "0308".to_owned(),
                specific_symbol: "99".to_owned(),
                originators_reference_information: "RF18539007547034".to_owned(),
                payment_note: "Faktura za sluzby".to_owned(),
                bank_accounts: vec![BankAccount {
                    iban: "SK96 1100 0000 0029 1859 9669".to_owned(),
                    bic: "tatrskbx".to_owned(),
                }],
                beneficiary: Beneficiary {
                    name: "Ján Novák".to_owned(),
                    street: "Hlavná 1".to_owned(),
                    city: "Košice".to_owned(),
                },
                ..Payment::default()
            },
            Payment {
                r#type: PaymentOptions::STANDING_ORDER,
                amount: 50.0,
                currency_code: currency::EUR.to_owned(),
                bank_accounts: sample_account(),
                beneficiary: Beneficiary {
                    name: "Landlord".to_owned(),
                    ..Beneficiary::default()
                },
                day: 15,
                month: Month::JANUARY | Month::JULY | Month::OCTOBER,
                periodicity: periodicity::MONTHLY.to_owned(),
                last_date: "20261215".to_owned(),
                ..Payment::default()
            },
            Payment {
                r#type: PaymentOptions::DIRECT_DEBIT,
                amount: 10.0,
                currency_code: currency::EUR.to_owned(),
                bank_accounts: sample_account(),
                beneficiary: Beneficiary {
                    name: "Utility Co".to_owned(),
                    ..Beneficiary::default()
                },
                direct_debit_scheme: DirectDebitScheme::SEPA,
                direct_debit_type: DirectDebitType::RECURRENT,
                dd_variable_symbol: "111".to_owned(),
                dd_specific_symbol: "222".to_owned(),
                dd_originators_reference_information: "REF-1".to_owned(),
                mandate_id: "MNDT-1".to_owned(),
                creditor_id: "CRED-1".to_owned(),
                contract_id: "CNTR-1".to_owned(),
                max_amount: 500.0,
                valid_till_date: "20270101".to_owned(),
                ..Payment::default()
            },
        ],
    };

    let encoded = pay::encode(&model).unwrap();
    let decoded = pay::decode(&encoded).unwrap();

    assert_eq!(decoded.invoice_id, "INV-2025");
    assert_eq!(decoded.payments.len(), 3);
    assert_eq!(
        decoded.payments[0].bank_accounts[0].iban,
        "SK9611000000002918599669"
    );
    assert_eq!(decoded.payments[0].bank_accounts[0].bic, "TATRSKBX");
    assert_eq!(decoded.payments[0].beneficiary.name, "Jan Novak");
    assert_eq!(decoded.payments[0].beneficiary.city, "Kosice");
    assert_eq!(
        decoded.payments[1].month,
        Month::JANUARY | Month::JULY | Month::OCTOBER
    );
    assert_eq!(decoded.payments[2].max_amount, 500.0);
    assert_eq!(
        decoded.payments[2].direct_debit_scheme,
        DirectDebitScheme::SEPA
    );
}

#[test]
fn property_based_round_trip_fifty_random_payments() {
    let valid_ibans = [
        "SK9611000000002918599669",
        "SK3112000000198742637541",
        "CZ6508000000192000145399",
        "DE89370400440532013000",
    ];
    let currencies = [currency::EUR, currency::CZK, currency::USD, currency::GBP];
    let periodicities = [
        periodicity::DAILY,
        periodicity::WEEKLY,
        periodicity::MONTHLY,
        periodicity::QUARTERLY,
        periodicity::ANNUALLY,
    ];

    let mut state: u64 = 0x5EED_CAFE_1234_5678;
    let mut next_u64 = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        state
    };

    for i in 0..50 {
        let kind = match next_u64() % 3 {
            0 => PaymentOptions::PAYMENT_ORDER,
            1 => PaymentOptions::STANDING_ORDER,
            _ => PaymentOptions::DIRECT_DEBIT,
        };
        let cents = (next_u64() % 1_000_000) as f64;
        let amount = cents / 100.0;
        let iban = valid_ibans[(next_u64() as usize) % valid_ibans.len()];
        let curr = currencies[(next_u64() as usize) % currencies.len()];

        let mut payment = Payment {
            r#type: kind,
            amount,
            currency_code: curr.to_owned(),
            variable_symbol: format!("{}", next_u64() % 10_000_000),
            bank_accounts: vec![BankAccount {
                iban: iban.to_owned(),
                bic: String::new(),
            }],
            beneficiary: Beneficiary {
                name: format!("Beneficiary {i}"),
                ..Beneficiary::default()
            },
            ..Payment::default()
        };

        if kind == PaymentOptions::STANDING_ORDER {
            payment.day = ((next_u64() % 28) + 1) as u8;
            payment.month = Month(1 << (next_u64() % 12));
            payment.periodicity =
                periodicities[(next_u64() as usize) % periodicities.len()].to_owned();
        } else if kind == PaymentOptions::DIRECT_DEBIT {
            payment.direct_debit_scheme = DirectDebitScheme::SEPA;
            payment.direct_debit_type = DirectDebitType::RECURRENT;
            payment.max_amount = (cents + 5_000.0) / 100.0;
            payment.mandate_id = format!("M-{i}");
        }

        let model = DataModel {
            invoice_id: format!("INV-{i}"),
            payments: vec![payment],
        };

        let qr = pay::encode(&model).unwrap();
        let decoded = pay::decode(&qr).unwrap();

        assert_eq!(decoded, model, "iteration {i}");
    }
}

#[test]
fn decode_errors() {
    let err = pay::decode("").unwrap_err();

    let Error::Decode(DecodeError { message, .. }) = err else {
        panic!("expected DecodeError, got {err:?}");
    };
    assert_eq!(message, decode_error_message::LZMA_DECOMPRESSION_FAILED);

    let qr = encode_base32hex(&[0x03, 0x00, 0x00, 0x00], false);

    let err = pay::decode(&qr).unwrap_err();

    let Error::Decode(DecodeError {
        message,
        extensions,
    }) = err
    else {
        panic!("expected DecodeError, got {err:?}");
    };
    assert_eq!(message, decode_error_message::UNSUPPORTED_VERSION);
    assert_eq!(extensions.get("version"), Some(&ExtensionValue::Uint(3)));

    let qr = encode_base32hex(&[0x10, 0x00, 0x00, 0x00], false);

    let err = pay::decode(&qr).unwrap_err();

    let Error::Decode(DecodeError {
        message,
        extensions,
    }) = err
    else {
        panic!("expected DecodeError, got {err:?}");
    };
    assert_eq!(message, "Expected bysquareType 0 (PAY), got 1");
    assert_eq!(
        extensions.get("bysquareType"),
        Some(&ExtensionValue::Uint(1))
    );

    let qr = encode_base32hex(
        &[0x00, 0x00, 0x10, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF],
        false,
    );

    let err = pay::decode(&qr).unwrap_err();

    let Error::Decode(DecodeError { message, .. }) = err else {
        panic!("expected DecodeError, got {err:?}");
    };
    assert_eq!(message, decode_error_message::LZMA_DECOMPRESSION_FAILED);

    // Payload length shorter than 4-byte CRC32 header
    let mut short_bytes = decode_base32hex(VALID_PAYMENT_ORDER_GOLDEN, true).unwrap();
    short_bytes[2] = 0x02;
    short_bytes[3] = 0x00;

    let err = pay::decode(&encode_base32hex(&short_bytes, false)).unwrap_err();

    let Error::Decode(DecodeError { message, .. }) = err else {
        panic!("expected DecodeError, got {err:?}");
    };
    assert_eq!(message, decode_error_message::LZMA_DECOMPRESSION_FAILED);

    // Truncated payload length fails decoding
    let mut trunc_bytes = decode_base32hex(VALID_PAYMENT_ORDER_GOLDEN, true).unwrap();
    trunc_bytes[2] = 0x10;
    trunc_bytes[3] = 0x00;

    let err = pay::decode(&encode_base32hex(&trunc_bytes, false)).unwrap_err();

    assert!(matches!(err, Error::Decode(DecodeError { .. })));

    // Oversized payload length on a non-EOS stream fails decoding
    let mut huge_bytes = decode_base32hex(VALID_PAYMENT_ORDER_GOLDEN, true).unwrap();
    huge_bytes[2] = 0xFF;
    huge_bytes[3] = 0xFF;

    let err = pay::decode(&encode_base32hex(&huge_bytes, false)).unwrap_err();

    assert!(matches!(err, Error::Decode(DecodeError { .. })));
}

#[test]
fn validation_checks_and_encode_options() {
    let mut model = DataModel {
        invoice_id: String::new(),
        payments: vec![Payment {
            r#type: PaymentOptions::PAYMENT_ORDER,
            amount: 100.0,
            currency_code: currency::EUR.to_owned(),
            bank_accounts: sample_account(),
            beneficiary: Beneficiary::default(),
            ..Payment::default()
        }],
    };

    let err = validate_data_model(&model, Version::V1_2_0).unwrap_err();

    assert_eq!(
        err,
        Error::Validation(ValidationError::new(
            "Beneficiary name is required.",
            "payments[0].beneficiary.name"
        ))
    );

    validate_data_model(&model, Version::V1_1_0).unwrap();

    let encoded_v110 = pay::encode_with_options(
        &model,
        EncodeOptions {
            deburr: true,
            validate: true,
            version: Version::V1_1_0,
        },
    )
    .unwrap();
    let raw = decode_base32hex(&encoded_v110, true).unwrap();

    assert_eq!(decode_header(&raw).version, Version::V1_1_0.0);

    // validate: false skips validation and deburr: false preserves diacritics
    model.payments[0].payment_note = "Faktúra".to_owned();
    model.payments[0].bank_accounts[0].iban = "NOT-AN-IBAN".to_owned();

    let unvalidated = pay::encode_with_options(
        &model,
        EncodeOptions {
            deburr: false,
            validate: false,
            version: Version::V1_2_0,
        },
    )
    .unwrap();
    let decoded = pay::decode(&unvalidated).unwrap();

    assert_eq!(decoded.payments[0].payment_note, "Faktúra");

    // Validation error paths
    model.payments[0].beneficiary.name = "John Doe".to_owned();
    let err = validate_data_model(&model, Version::V1_2_0).unwrap_err();
    assert!(matches!(
        err,
        Error::Validation(ValidationError { ref path, .. }) if path == "payments[0].bankAccounts[0].iban"
    ));

    model.payments[0].bank_accounts[0].iban = "SK9611000000002918599669".to_owned();
    model.payments[0].bank_accounts[0].bic = "BAD".to_owned();
    let err = validate_data_model(&model, Version::V1_2_0).unwrap_err();
    assert!(matches!(
        err,
        Error::Validation(ValidationError { ref path, .. }) if path == "payments[0].bankAccounts[0].bic"
    ));

    model.payments[0].bank_accounts[0].bic.clear();
    model.payments[0].currency_code = "eur".to_owned();
    let err = validate_data_model(&model, Version::V1_2_0).unwrap_err();
    assert!(matches!(
        err,
        Error::Validation(ValidationError { ref path, .. }) if path == "payments[0].currencyCode"
    ));

    model.payments[0].currency_code = currency::EUR.to_owned();
    model.payments[0].amount = -1.0;
    let err = validate_data_model(&model, Version::V1_2_0).unwrap_err();
    assert!(matches!(
        err,
        Error::Validation(ValidationError { ref path, .. }) if path == "payments[0].amount"
    ));

    model.payments[0].amount = 10.0;
    model.payments[0].payment_due_date = "20230229".to_owned();
    let err = validate_data_model(&model, Version::V1_2_0).unwrap_err();
    assert!(matches!(
        err,
        Error::Validation(ValidationError { ref path, .. }) if path == "payments[0].paymentDueDate"
    ));

    // Standing order lastDate
    model.payments[0].payment_due_date.clear();
    model.payments[0].r#type = PaymentOptions::STANDING_ORDER;
    model.payments[0].last_date = "20240431".to_owned();
    let err = validate_data_model(&model, Version::V1_2_0).unwrap_err();
    assert!(matches!(
        err,
        Error::Validation(ValidationError { ref path, .. }) if path == "payments[0].lastDate"
    ));

    // Direct debit maxAmount and validTillDate
    model.payments[0].last_date.clear();
    model.payments[0].r#type = PaymentOptions::DIRECT_DEBIT;
    model.payments[0].max_amount = -5.0;
    let err = validate_data_model(&model, Version::V1_2_0).unwrap_err();
    assert!(matches!(
        err,
        Error::Validation(ValidationError { ref path, .. }) if path == "payments[0].maxAmount"
    ));

    model.payments[0].max_amount = 50.0;
    model.payments[0].valid_till_date = "20251301".to_owned();
    let err = validate_data_model(&model, Version::V1_2_0).unwrap_err();
    assert!(matches!(
        err,
        Error::Validation(ValidationError { ref path, .. }) if path == "payments[0].validTillDate"
    ));
}
