//! PAY by square QR decoding and deserialization.

use crate::errors::{DecodeError, Result, decode_error_message};
use crate::field;
use crate::header::decode_envelope;
use crate::pay::types::{
    BankAccount, Beneficiary, DataModel, DirectDebitScheme, DirectDebitType, Month, Payment,
    PaymentOptions,
};

/// Parses the tab-separated PAY by square payload back into a [`DataModel`].
///
/// `@see 3.14.`
pub(crate) fn deserialize(tab_string: &str) -> Result<DataModel> {
    let data: Vec<&str> = tab_string.split('\t').collect();
    let mut i = 0;

    let mut next = || -> &str {
        if i >= data.len() {
            return "";
        }

        let value = data[i];
        i += 1;

        value
    };

    let invoice_id = next().to_owned();
    let payments_count = field::decode_count(next(), data.len());
    let mut payments = Vec::with_capacity(payments_count);

    for _ in 0..payments_count {
        let payment_type = field::parse_number(next()) as u8;
        let amount = field::parse_float(next());
        let currency_code = next().to_owned();
        let payment_due_date = next().to_owned();
        let variable_symbol = next().to_owned();
        let constant_symbol = next().to_owned();
        let specific_symbol = next().to_owned();
        let originators_reference_information = next().to_owned();
        let payment_note = next().to_owned();

        let bank_accounts_count = field::decode_count(next(), data.len());
        let mut bank_accounts = Vec::with_capacity(bank_accounts_count);

        for _ in 0..bank_accounts_count {
            let iban = next();
            if iban.is_empty() {
                return Err(DecodeError::new(decode_error_message::MISSING_IBAN).into());
            }

            let bic = next().to_owned();
            bank_accounts.push(BankAccount {
                iban: iban.to_owned(),
                bic,
            });
        }

        let mut payment = Payment {
            r#type: PaymentOptions(payment_type),
            amount,
            currency_code,
            payment_due_date,
            variable_symbol,
            constant_symbol,
            specific_symbol,
            originators_reference_information,
            payment_note,
            bank_accounts,
            ..Payment::default()
        };

        // Consume extension fields whenever the flag is "1" to keep fields aligned.
        if next() == "1" {
            let day = field::parse_number(next()) as u8;
            let month = field::parse_number(next()) as u16;
            let periodicity = next().to_owned();
            let last_date = next().to_owned();

            if payment.r#type == PaymentOptions::STANDING_ORDER {
                payment.day = day;
                payment.month = Month(month);
                payment.periodicity = periodicity;
                payment.last_date = last_date;
            }
        }

        if next() == "1" {
            let scheme = field::parse_number(next()) as u8;
            let dd_type = field::parse_number(next()) as u8;
            let dd_variable_symbol = next().to_owned();
            let dd_specific_symbol = next().to_owned();
            let dd_originators_reference_information = next().to_owned();
            let mandate_id = next().to_owned();
            let creditor_id = next().to_owned();
            let contract_id = next().to_owned();
            let max_amount = field::parse_float(next());
            let valid_till_date = next().to_owned();

            if payment.r#type == PaymentOptions::DIRECT_DEBIT {
                payment.direct_debit_scheme = DirectDebitScheme(scheme);
                payment.direct_debit_type = DirectDebitType(dd_type);
                payment.dd_variable_symbol = dd_variable_symbol;
                payment.dd_specific_symbol = dd_specific_symbol;
                payment.dd_originators_reference_information = dd_originators_reference_information;
                payment.mandate_id = mandate_id;
                payment.creditor_id = creditor_id;
                payment.contract_id = contract_id;
                payment.max_amount = max_amount;
                payment.valid_till_date = valid_till_date;
            }
        }

        payments.push(payment);
    }

    for payment in &mut payments {
        payment.beneficiary = Beneficiary {
            name: next().to_owned(),
            street: next().to_owned(),
            city: next().to_owned(),
        };
    }

    Ok(DataModel {
        invoice_id,
        payments,
    })
}

/// Decodes a Base32Hex PAY by square QR string into a [`DataModel`].
///
/// The header must carry `bysquare_type == 0x00`.
///
/// `@see 3.16.`
pub fn decode(qr: &str) -> Result<DataModel> {
    let (_, decoded) = decode_envelope(qr, 0x00, "PAY")?;

    deserialize(&decoded)
}
