//! PAY by square (`bysquareType = 0x00`) encoding, decoding, and validation.

mod decode;
mod encode;
mod types;
mod validations;

pub use decode::decode;
pub use encode::{EncodeOptions, encode, encode_with_options};
pub use types::{
    BankAccount, Beneficiary, DataModel, Day, DirectDebitScheme, DirectDebitType, Month, Payment,
    PaymentOptions, currency, periodicity,
};
pub use validations::{validate_bank_account, validate_data_model, validate_simple_payment};

#[cfg(test)]
pub(crate) use decode::deserialize;
#[cfg(test)]
pub(crate) use encode::serialize;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DecodeError, Error, decode_error_message};

    #[test]
    fn deserialize_caps_payment_count() {
        let model = deserialize("\t99999999").unwrap();

        assert!(model.payments.len() <= 2);
    }

    #[test]
    fn deserialize_missing_iban_errors() {
        let serialized = "random-id\t1\t1\t100\tEUR\t\t123\t\t\t\t\t1\t\t\t0\t0\t\t\t";

        let err = deserialize(serialized).unwrap_err();

        let Error::Decode(DecodeError { message, .. }) = err else {
            panic!("expected DecodeError, got {err:?}");
        };
        assert_eq!(message, decode_error_message::MISSING_IBAN);
    }

    #[test]
    fn serialize_matches_expected_tab_format() {
        let model = DataModel {
            invoice_id: "test-001".to_owned(),
            payments: vec![Payment {
                r#type: PaymentOptions::PAYMENT_ORDER,
                amount: 100.0,
                currency_code: currency::EUR.to_owned(),
                variable_symbol: "123".to_owned(),
                bank_accounts: vec![BankAccount {
                    iban: "SK9611000000002918599669".to_owned(),
                    bic: String::new(),
                }],
                beneficiary: Beneficiary {
                    name: "John Doe".to_owned(),
                    ..Beneficiary::default()
                },
                ..Payment::default()
            }],
        };

        let raw = serialize(&model);
        let back = deserialize(&raw).unwrap();

        assert_eq!(
            raw,
            "test-001\t1\t1\t100\tEUR\t\t123\t\t\t\t\t1\tSK9611000000002918599669\t\t0\t0\tJohn Doe\t\t"
        );
        assert_eq!(back, model);
    }
}
