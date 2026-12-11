//! Invoice by square data model validation.

use crate::errors::{Result, ValidationError};
use crate::field;
use crate::invoice::types::{DataModel, InvoiceDocumentType, SingleInvoiceLine};

mod error_messages {
    pub const REQUIRED: &str = "Field is required.";
    pub const DOCUMENT_TYPE: &str = "Invalid documentType. Must be an integer in range [0, 4].";
    pub const CURRENCY_CODE: &str =
        "Invalid currency code. Must be 3 uppercase letters (ISO 4217).";
    pub const COUNTRY_CODE: &str = "Invalid country code. Must be 3 uppercase letters.";
    pub const FOREIGN_CURRENCY_GROUP: &str = "When any of foreignCurrencyCode, currRate, or referenceCurrRate is set, all three are required.";
    pub const INVOICE_LINE_CHOICE: &str =
        "Exactly one of numberOfInvoiceLines or singleInvoiceLine must be set.";
    pub const ITEM_CHOICE: &str = "Exactly one of itemName or itemEanCode must be set.";
    pub const TAX_CATEGORY_SUMMARIES_EMPTY: &str = "At least one tax category summary is required.";
    pub const CLASSIFIED_TAX_CATEGORY: &str =
        "classifiedTaxCategory must be a number in range [0, 1].";
    pub const FINITE_NUMBER: &str = "Field must be a finite number.";
    pub const DATE: &str = "Invalid date. Make sure YYYYMMDD format is used.";
    pub const PERIOD_DATE_CONSISTENCY: &str = "Both periodFromDate and periodToDate must be set together, and periodFromDate must not be after periodToDate.";
    pub const NUMBER_OF_INVOICE_LINES_POSITIVE: &str =
        "numberOfInvoiceLines must be a positive integer.";
}

fn validate_required(value: &str, path: &str) -> Result<()> {
    if value.is_empty() {
        return Err(ValidationError::new(error_messages::REQUIRED, path).into());
    }

    Ok(())
}

fn validate_date(value: &str, path: &str) -> Result<()> {
    if !value.is_empty() && !field::is_valid_date(value) {
        return Err(ValidationError::new(error_messages::DATE, path).into());
    }

    Ok(())
}

fn validate_finite(value: f64, path: &str) -> Result<()> {
    if !value.is_finite() {
        return Err(ValidationError::new(error_messages::FINITE_NUMBER, path).into());
    }

    Ok(())
}

/// Validates a complete Invoice by square [`DataModel`].
pub fn validate_data_model(model: &DataModel) -> Result<()> {
    if model.document_type > InvoiceDocumentType::ADVANCE_INVOICE {
        return Err(ValidationError::new(error_messages::DOCUMENT_TYPE, "documentType").into());
    }

    validate_required(&model.invoice_id, "invoiceId")?;
    validate_required(&model.issue_date, "issueDate")?;
    validate_date(&model.issue_date, "issueDate")?;
    validate_date(&model.tax_point_date, "taxPointDate")?;
    validate_required(&model.local_currency_code, "localCurrencyCode")?;

    if !field::is_valid_currency_code(&model.local_currency_code) {
        return Err(
            ValidationError::new(error_messages::CURRENCY_CODE, "localCurrencyCode").into(),
        );
    }

    // Foreign currency group validation
    let has_foreign = !model.foreign_currency_code.is_empty();
    let has_curr_rate = model.curr_rate != 0.0;
    let has_ref_rate = model.reference_curr_rate != 0.0;

    if has_foreign != has_curr_rate || has_foreign != has_ref_rate {
        return Err(ValidationError::new(
            error_messages::FOREIGN_CURRENCY_GROUP,
            "foreignCurrencyCode",
        )
        .into());
    }

    if has_foreign && !field::is_valid_currency_code(&model.foreign_currency_code) {
        return Err(
            ValidationError::new(error_messages::CURRENCY_CODE, "foreignCurrencyCode").into(),
        );
    }

    validate_finite(model.curr_rate, "currRate")?;
    validate_finite(model.reference_curr_rate, "referenceCurrRate")?;

    // Supplier party
    validate_required(
        &model.supplier_party.party.party_name,
        "supplierParty.partyName",
    )?;
    validate_required(
        &model.supplier_party.postal_address.street_name,
        "supplierParty.postalAddress.streetName",
    )?;
    validate_required(
        &model.supplier_party.postal_address.city_name,
        "supplierParty.postalAddress.cityName",
    )?;
    validate_required(
        &model.supplier_party.postal_address.postal_zone,
        "supplierParty.postalAddress.postalZone",
    )?;
    validate_required(
        &model.supplier_party.postal_address.country,
        "supplierParty.postalAddress.country",
    )?;

    if !model.supplier_party.postal_address.country.is_empty()
        && !field::is_valid_country_code(&model.supplier_party.postal_address.country)
    {
        return Err(ValidationError::new(
            error_messages::COUNTRY_CODE,
            "supplierParty.postalAddress.country",
        )
        .into());
    }

    // Customer party
    validate_required(
        &model.customer_party.party.party_name,
        "customerParty.partyName",
    )?;

    // Invoice line choice
    let has_line_count = model.number_of_invoice_lines.is_some();
    let has_single_line = model.single_invoice_line.is_some();
    if has_line_count == has_single_line {
        return Err(ValidationError::new(
            error_messages::INVOICE_LINE_CHOICE,
            "numberOfInvoiceLines",
        )
        .into());
    }

    if let Some(num_lines) = model.number_of_invoice_lines
        && num_lines <= 0
    {
        return Err(ValidationError::new(
            error_messages::NUMBER_OF_INVOICE_LINES_POSITIVE,
            "numberOfInvoiceLines",
        )
        .into());
    }

    if let Some(line) = &model.single_invoice_line {
        validate_single_invoice_line(line)?;
    }

    // Tax category summaries
    if model.tax_category_summaries.is_empty() {
        return Err(ValidationError::new(
            error_messages::TAX_CATEGORY_SUMMARIES_EMPTY,
            "taxCategorySummaries",
        )
        .into());
    }

    for (idx, summary) in model.tax_category_summaries.iter().enumerate() {
        let prefix = format!("taxCategorySummaries[{idx}]");

        if !(summary.classified_tax_category >= 0.0 && summary.classified_tax_category <= 1.0) {
            return Err(ValidationError::new(
                error_messages::CLASSIFIED_TAX_CATEGORY,
                format!("{prefix}.classifiedTaxCategory"),
            )
            .into());
        }

        validate_finite(
            summary.tax_exclusive_amount,
            &format!("{prefix}.taxExclusiveAmount"),
        )?;
        validate_finite(summary.tax_amount, &format!("{prefix}.taxAmount"))?;
        validate_finite(
            summary.already_claimed_tax_exclusive_amount,
            &format!("{prefix}.alreadyClaimedTaxExclusiveAmount"),
        )?;
        validate_finite(
            summary.already_claimed_tax_amount,
            &format!("{prefix}.alreadyClaimedTaxAmount"),
        )?;
    }

    validate_finite(
        model.monetary_summary.payable_rounding_amount,
        "monetarySummary.payableRoundingAmount",
    )?;
    validate_finite(
        model.monetary_summary.paid_deposits_amount,
        "monetarySummary.paidDepositsAmount",
    )?;

    Ok(())
}

fn validate_single_invoice_line(line: &SingleInvoiceLine) -> Result<()> {
    let has_name = !line.item_name.is_empty();
    let has_ean = !line.item_ean_code.is_empty();
    if has_name == has_ean {
        return Err(ValidationError::new(
            error_messages::ITEM_CHOICE,
            "singleInvoiceLine.itemName",
        )
        .into());
    }

    validate_finite(line.invoiced_quantity, "singleInvoiceLine.invoicedQuantity")?;

    let has_from = !line.period_from_date.is_empty();
    let has_to = !line.period_to_date.is_empty();
    if has_from != has_to {
        return Err(ValidationError::new(
            error_messages::PERIOD_DATE_CONSISTENCY,
            "singleInvoiceLine.periodFromDate",
        )
        .into());
    }

    if !has_from {
        return Ok(());
    }

    validate_date(&line.period_from_date, "singleInvoiceLine.periodFromDate")?;
    validate_date(&line.period_to_date, "singleInvoiceLine.periodToDate")?;

    if line.period_from_date > line.period_to_date {
        return Err(ValidationError::new(
            error_messages::PERIOD_DATE_CONSISTENCY,
            "singleInvoiceLine.periodFromDate",
        )
        .into());
    }

    Ok(())
}
