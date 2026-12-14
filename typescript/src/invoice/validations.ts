import { ValidationError } from "../errors.js";
import { isValidDate } from "../field.js";
import {
	type DataModel,
	InvoiceDocumentType,
} from "./types.js";

const ErrorMessages = {
	Required: "Field is required.",
	DocumentType: "Invalid documentType. Must be an integer in range [0, 4].",
	CurrencyCode: "Invalid currency code. Must be 3 uppercase letters (ISO 4217).",
	CountryCode: "Invalid country code. Must be 3 uppercase letters.",
	ForeignCurrencyGroup: "When any of foreignCurrencyCode, currRate, or referenceCurrRate is set, all three are required.",
	InvoiceLineChoice: "Exactly one of numberOfInvoiceLines or singleInvoiceLine must be set.",
	ItemChoice: "Exactly one of itemName or itemEanCode must be set.",
	TaxCategorySummariesEmpty: "At least one tax category summary is required.",
	ClassifiedTaxCategory: "classifiedTaxCategory must be a number in range [0, 1].",
	FiniteNumber: "Field must be a finite number.",
	PositiveNumber: "Field must be a positive number.",
	PaymentMeans: "paymentMeans must be an integer in range [0, 127].",
	Date: "Invalid date. Make sure YYYYMMDD format is used.",
	PeriodDateConsistency: "Both periodFromDate and periodToDate must be set together, and periodFromDate must not be after periodToDate.",
	NumberOfInvoiceLines: "numberOfInvoiceLines must be a whole number, not negative.",
} as const;

const MAX_PAYMENT_MEANS = 0x7F;

const CURRENCY_CODE_REGEX = /^[A-Z]{3}$/;

function validateRequired(value: unknown, path: string): void {
	if (value === undefined || value === null || value === "") {
		throw new ValidationError(ErrorMessages.Required, path);
	}
}

function validateDate(value: string | undefined, path: string): void {
	if (value && !isValidDate(value)) {
		throw new ValidationError(ErrorMessages.Date, path);
	}
}

function validateFinite(value: number | undefined, path: string): void {
	if (value !== undefined && !Number.isFinite(value)) {
		throw new ValidationError(ErrorMessages.FiniteNumber, path);
	}
}

export function validateDataModel(model: DataModel): void {
	if (
		!Number.isInteger(model.documentType)
		|| model.documentType < 0
		|| model.documentType > InvoiceDocumentType.AdvanceInvoice
	) {
		throw new ValidationError(ErrorMessages.DocumentType, "documentType");
	}

	validateRequired(model.invoiceId, "invoiceId");
	validateRequired(model.issueDate, "issueDate");
	validateDate(model.issueDate, "issueDate");
	validateDate(model.taxPointDate, "taxPointDate");
	validateRequired(model.localCurrencyCode, "localCurrencyCode");

	if (!CURRENCY_CODE_REGEX.test(model.localCurrencyCode)) {
		throw new ValidationError(ErrorMessages.CurrencyCode, "localCurrencyCode");
	}

	validateFinite(model.currRate, "currRate");
	validateFinite(model.referenceCurrRate, "referenceCurrRate");

	const hasForeign = Boolean(model.foreignCurrencyCode);
	const hasCurrRate = Boolean(model.currRate);
	const hasRefRate = Boolean(model.referenceCurrRate);

	if (hasForeign !== hasCurrRate || hasForeign !== hasRefRate) {
		throw new ValidationError(ErrorMessages.ForeignCurrencyGroup, "foreignCurrencyCode");
	}

	if (hasForeign && !CURRENCY_CODE_REGEX.test(model.foreignCurrencyCode!)) {
		throw new ValidationError(ErrorMessages.CurrencyCode, "foreignCurrencyCode");
	}

	if (hasCurrRate && model.currRate! < 0) {
		throw new ValidationError(ErrorMessages.PositiveNumber, "currRate");
	}

	if (hasRefRate && model.referenceCurrRate! < 0) {
		throw new ValidationError(ErrorMessages.PositiveNumber, "referenceCurrRate");
	}

	// Supplier party
	validateRequired(model.supplierParty, "supplierParty");
	validateRequired(model.supplierParty.partyName, "supplierParty.partyName");
	validateRequired(model.supplierParty.postalAddress, "supplierParty.postalAddress");

	validateRequired(
		model.supplierParty.postalAddress.streetName,
		"supplierParty.postalAddress.streetName",
	);

	validateRequired(
		model.supplierParty.postalAddress.cityName,
		"supplierParty.postalAddress.cityName",
	);

	validateRequired(
		model.supplierParty.postalAddress.postalZone,
		"supplierParty.postalAddress.postalZone",
	);

	validateRequired(
		model.supplierParty.postalAddress.country,
		"supplierParty.postalAddress.country",
	);

	if (
		model.supplierParty.postalAddress.country
		&& !CURRENCY_CODE_REGEX.test(model.supplierParty.postalAddress.country)
	) {
		throw new ValidationError(ErrorMessages.CountryCode, "supplierParty.postalAddress.country");
	}

	// Customer party
	validateRequired(model.customerParty, "customerParty");
	validateRequired(model.customerParty.partyName, "customerParty.partyName");

	// Invoice line choice
	const hasLineCount = model.numberOfInvoiceLines != null;
	const hasSingleLine = model.singleInvoiceLine != null;
	if (hasLineCount === hasSingleLine) {
		throw new ValidationError(ErrorMessages.InvoiceLineChoice, "numberOfInvoiceLines");
	}

	if (
		hasLineCount
		&& (!Number.isSafeInteger(model.numberOfInvoiceLines) || model.numberOfInvoiceLines! < 0)
	) {
		throw new ValidationError(
			ErrorMessages.NumberOfInvoiceLines,
			"numberOfInvoiceLines",
		);
	}

	// Single invoice line validation
	if (model.singleInvoiceLine) {
		const line = model.singleInvoiceLine;
		const hasName = line.itemName !== undefined && line.itemName !== "";
		const hasEan = line.itemEanCode !== undefined && line.itemEanCode !== "";
		if (hasName === hasEan) {
			throw new ValidationError(ErrorMessages.ItemChoice, "singleInvoiceLine.itemName");
		}

		validateFinite(line.invoicedQuantity, "singleInvoiceLine.invoicedQuantity");

		const hasFrom = Boolean(line.periodFromDate);
		const hasTo = Boolean(line.periodToDate);
		if (hasFrom !== hasTo) {
			throw new ValidationError(
				ErrorMessages.PeriodDateConsistency,
				"singleInvoiceLine.periodFromDate",
			);
		}
		if (hasFrom && hasTo) {
			validateDate(line.periodFromDate, "singleInvoiceLine.periodFromDate");
			validateDate(line.periodToDate, "singleInvoiceLine.periodToDate");
			if (line.periodFromDate! > line.periodToDate!) {
				throw new ValidationError(
					ErrorMessages.PeriodDateConsistency,
					"singleInvoiceLine.periodFromDate",
				);
			}
		}
	}

	// Tax category summaries
	if (!model.taxCategorySummaries || model.taxCategorySummaries.length === 0) {
		throw new ValidationError(
			ErrorMessages.TaxCategorySummariesEmpty,
			"taxCategorySummaries",
		);
	}

	for (const [index, summary] of model.taxCategorySummaries.entries()) {
		const path = `taxCategorySummaries[${index}]`;
		// Written as a range the value must be in, so NaN fails it too.
		if (!(summary.classifiedTaxCategory >= 0 && summary.classifiedTaxCategory <= 1)) {
			throw new ValidationError(
				ErrorMessages.ClassifiedTaxCategory,
				`${path}.classifiedTaxCategory`,
			);
		}

		validateFinite(summary.taxExclusiveAmount, `${path}.taxExclusiveAmount`);
		validateFinite(summary.taxAmount, `${path}.taxAmount`);
		validateFinite(
			summary.alreadyClaimedTaxExclusiveAmount,
			`${path}.alreadyClaimedTaxExclusiveAmount`,
		);
		validateFinite(summary.alreadyClaimedTaxAmount, `${path}.alreadyClaimedTaxAmount`);
	}

	// Monetary summary
	validateRequired(model.monetarySummary, "monetarySummary");
	validateFinite(model.monetarySummary.payableRoundingAmount, "monetarySummary.payableRoundingAmount");
	validateFinite(model.monetarySummary.paidDepositsAmount, "monetarySummary.paidDepositsAmount");

	if (
		model.paymentMeans !== undefined
		&& (!Number.isSafeInteger(model.paymentMeans) || model.paymentMeans < 0 || model.paymentMeans > MAX_PAYMENT_MEANS)
	) {
		throw new ValidationError(ErrorMessages.PaymentMeans, "paymentMeans");
	}
}
