//! PAY by square data model validation.

use crate::errors::{Result, ValidationError};
use crate::field;
use crate::pay::types::{BankAccount, DataModel, Payment, PaymentOptions};
use crate::types::Version;

mod error_messages {
    pub const IBAN: &str = "Invalid IBAN. Make sure ISO 13616 format is used.";
    pub const BIC: &str = "Invalid BIC. Make sure ISO 9362 format is used.";
    pub const CURRENCY_CODE: &str =
        "Invalid currency code. Must be 3 uppercase letters (ISO 4217).";
    pub const DATE: &str = "Invalid date. Make sure YYYYMMDD format is used.";
    pub const AMOUNT: &str =
        "Invalid amount. Make sure it is not negative and has at most 15 characters.";
    pub const BENEFICIARY_NAME: &str = "Beneficiary name is required.";
}

/// Validates a bank account's IBAN and, when present, BIC.
pub fn validate_bank_account(bank_account: &BankAccount, path: &str) -> Result<()> {
    if !field::is_valid_iban(&bank_account.iban) {
        return Err(ValidationError::new(error_messages::IBAN, format!("{path}.iban")).into());
    }

    if !bank_account.bic.is_empty() && !field::is_valid_bic(&bank_account.bic) {
        return Err(ValidationError::new(error_messages::BIC, format!("{path}.bic")).into());
    }

    Ok(())
}

/// Validates one payment entry: its bank accounts, amounts, currency code,
/// dates, and (for version `>= 1.2.0`) beneficiary name.
pub fn validate_simple_payment(payment: &Payment, path: &str, version: Version) -> Result<()> {
    for (index, bank_account) in payment.bank_accounts.iter().enumerate() {
        validate_bank_account(bank_account, &format!("{path}.bankAccounts[{index}]"))?;
    }

    if !field::is_valid_amount(payment.amount) {
        return Err(ValidationError::new(error_messages::AMOUNT, format!("{path}.amount")).into());
    }

    if payment.r#type == PaymentOptions::DIRECT_DEBIT && !field::is_valid_amount(payment.max_amount)
    {
        return Err(
            ValidationError::new(error_messages::AMOUNT, format!("{path}.maxAmount")).into(),
        );
    }

    if !field::is_valid_currency_code(&payment.currency_code) {
        return Err(ValidationError::new(
            error_messages::CURRENCY_CODE,
            format!("{path}.currencyCode"),
        )
        .into());
    }

    if !payment.payment_due_date.is_empty() && !field::is_valid_date(&payment.payment_due_date) {
        return Err(
            ValidationError::new(error_messages::DATE, format!("{path}.paymentDueDate")).into(),
        );
    }

    if payment.r#type == PaymentOptions::STANDING_ORDER
        && !payment.last_date.is_empty()
        && !field::is_valid_date(&payment.last_date)
    {
        return Err(ValidationError::new(error_messages::DATE, format!("{path}.lastDate")).into());
    }

    if payment.r#type == PaymentOptions::DIRECT_DEBIT
        && !payment.valid_till_date.is_empty()
        && !field::is_valid_date(&payment.valid_till_date)
    {
        return Err(
            ValidationError::new(error_messages::DATE, format!("{path}.validTillDate")).into(),
        );
    }

    if version >= Version::V1_2_0 && payment.beneficiary.name.is_empty() {
        return Err(ValidationError::new(
            error_messages::BENEFICIARY_NAME,
            format!("{path}.beneficiary.name"),
        )
        .into());
    }

    Ok(())
}

/// Validates every payment in `data_model` against the given BySquare `version`.
pub fn validate_data_model(data_model: &DataModel, version: Version) -> Result<()> {
    for (index, payment) in data_model.payments.iter().enumerate() {
        validate_simple_payment(payment, &format!("payments[{index}]"), version)?;
    }

    Ok(())
}
