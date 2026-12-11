//! PAY by square serialization and QR encoding.

use crate::deburr::deburr;
use crate::errors::Result;
use crate::field;
use crate::header::encode_envelope;
use crate::pay::types::{DataModel, PaymentOptions};
use crate::pay::validations::validate_data_model;
use crate::types::Version;

/// Options controlling [`encode_with_options`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodeOptions {
    /// Remove diacritics from free-text fields before encoding.
    pub deburr: bool,
    /// Validate the model before encoding.
    pub validate: bool,
    /// BySquare specification version written to the header.
    pub version: Version,
}

impl Default for EncodeOptions {
    fn default() -> Self {
        Self {
            deburr: true,
            validate: true,
            version: Version::V1_2_0,
        }
    }
}

/// Serializes `data` into the tab-separated PAY by square payload.
///
/// `@see 3.8.`
pub(crate) fn serialize(data: &DataModel) -> String {
    let mut s = Vec::with_capacity(32);

    s.push(field::sanitize(&data.invoice_id));
    s.push(data.payments.len().to_string());

    for p in &data.payments {
        s.push(p.r#type.0.to_string());
        s.push(field::format_float(p.amount));
        s.push(field::sanitize(&p.currency_code));
        s.push(field::sanitize(&p.payment_due_date));
        s.push(field::sanitize(&p.variable_symbol));
        s.push(field::sanitize(&p.constant_symbol));
        s.push(field::sanitize(&p.specific_symbol));
        s.push(field::sanitize(&p.originators_reference_information));
        s.push(field::sanitize(&p.payment_note));
        s.push(p.bank_accounts.len().to_string());

        for ba in &p.bank_accounts {
            s.push(field::format_account_code(&ba.iban));
            s.push(field::format_account_code(&ba.bic));
        }

        if p.r#type == PaymentOptions::STANDING_ORDER {
            s.push("1".to_owned());
            s.push(field::format_int(i64::from(p.day)));
            s.push(field::format_int(i64::from(p.month.0)));
            s.push(field::sanitize(&p.periodicity));
            s.push(field::sanitize(&p.last_date));
        } else {
            s.push("0".to_owned());
        }

        if p.r#type == PaymentOptions::DIRECT_DEBIT {
            s.push("1".to_owned());
            s.push(field::format_int(i64::from(p.direct_debit_scheme.0)));
            s.push(field::format_int(i64::from(p.direct_debit_type.0)));
            s.push(field::sanitize(&p.dd_variable_symbol));
            s.push(field::sanitize(&p.dd_specific_symbol));
            s.push(field::sanitize(&p.dd_originators_reference_information));
            s.push(field::sanitize(&p.mandate_id));
            s.push(field::sanitize(&p.creditor_id));
            s.push(field::sanitize(&p.contract_id));
            s.push(field::format_float(p.max_amount));
            s.push(field::sanitize(&p.valid_till_date));
        } else {
            s.push("0".to_owned());
        }
    }

    for p in &data.payments {
        s.push(field::sanitize(&p.beneficiary.name));
        s.push(field::sanitize(&p.beneficiary.street));
        s.push(field::sanitize(&p.beneficiary.city));
    }

    s.join("\t")
}

fn remove_diacritics(model: &mut DataModel) {
    for payment in &mut model.payments {
        payment.payment_note = deburr(&payment.payment_note);
        payment.beneficiary.name = deburr(&payment.beneficiary.name);
        payment.beneficiary.city = deburr(&payment.beneficiary.city);
        payment.beneficiary.street = deburr(&payment.beneficiary.street);
    }
}

/// Encodes `model` into a PAY by square QR string using default options
/// (`deburr = true`, `validate = true`, `version = Version::V1_2_0`).
///
/// # Examples
///
/// ```
/// use bysquare::pay::{
///     self, BankAccount, Beneficiary, DataModel, Payment, PaymentOptions, currency,
/// };
///
/// let model = DataModel {
///     payments: vec![Payment {
///         r#type: PaymentOptions::PAYMENT_ORDER,
///         amount: 100.0,
///         currency_code: currency::EUR.to_owned(),
///         bank_accounts: vec![BankAccount {
///             iban: "SK9611000000002918599669".to_owned(),
///             bic: String::new(),
///         }],
///         beneficiary: Beneficiary {
///             name: "John Doe".to_owned(),
///             ..Beneficiary::default()
///         },
///         ..Payment::default()
///     }],
///     ..DataModel::default()
/// };
///
/// let qr = pay::encode(&model)?;
/// let decoded = pay::decode(&qr)?;
/// assert_eq!(decoded.payments[0].amount, 100.0);
/// # Ok::<(), bysquare::Error>(())
/// ```
///
/// `@see 3.16.`
pub fn encode(model: &DataModel) -> Result<String> {
    encode_with_options(model, EncodeOptions::default())
}

/// Encodes `model` into a PAY by square QR string using explicit [`EncodeOptions`].
///
/// `@see 3.16.`
pub fn encode_with_options(model: &DataModel, options: EncodeOptions) -> Result<String> {
    let mut working = model.clone();

    if options.deburr {
        remove_diacritics(&mut working);
    }

    if options.validate {
        validate_data_model(&working, options.version)?;
    }

    let payload_tabbed = serialize(&working);

    encode_envelope(&payload_tabbed, 0x00, options.version, 0x00)
}
