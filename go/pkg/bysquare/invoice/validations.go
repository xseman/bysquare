package invoice

import (
	"math"
	"regexp"
	"strconv"

	"github.com/xseman/bysquare/go/pkg/bysquare"
	"github.com/xseman/bysquare/go/pkg/bysquare/internal/field"
)

var errorMessages = struct {
	Required                  string
	DocumentType              string
	CurrencyCode              string
	CountryCode               string
	ForeignCurrencyGroup      string
	InvoiceLineChoice         string
	ItemChoice                string
	TaxCategorySummariesEmpty string
	ClassifiedTaxCategory     string
	FiniteNumber              string
	PositiveNumber            string
	PaymentMeans              string
	Date                      string
	PeriodDateConsistency     string
	NumberOfInvoiceLines      string
}{
	Required:                  "Field is required.",
	DocumentType:              "Invalid documentType. Must be an integer in range [0, 4].",
	CurrencyCode:              "Invalid currency code. Must be 3 uppercase letters (ISO 4217).",
	CountryCode:               "Invalid country code. Must be 3 uppercase letters.",
	ForeignCurrencyGroup:      "When any of foreignCurrencyCode, currRate, or referenceCurrRate is set, all three are required.",
	InvoiceLineChoice:         "Exactly one of numberOfInvoiceLines or singleInvoiceLine must be set.",
	ItemChoice:                "Exactly one of itemName or itemEanCode must be set.",
	TaxCategorySummariesEmpty: "At least one tax category summary is required.",
	ClassifiedTaxCategory:     "classifiedTaxCategory must be a number in range [0, 1].",
	FiniteNumber:              "Field must be a finite number.",
	PositiveNumber:            "Field must be a positive number.",
	PaymentMeans:              "paymentMeans must be an integer in range [0, 127].",
	Date:                      "Invalid date. Make sure YYYYMMDD format is used.",
	PeriodDateConsistency:     "Both periodFromDate and periodToDate must be set together, and periodFromDate must not be after periodToDate.",
	NumberOfInvoiceLines:      "numberOfInvoiceLines must be a whole number, not negative.",
}

const maxPaymentMeans PaymentMean = 0x7F

var currencyCodeRegex = regexp.MustCompile(`^[A-Z]{3}$`)

func validateRequired(value, path string) error {
	if value == "" {
		return &bysquare.ValidationError{
			Message: errorMessages.Required,
			Path:    path,
		}
	}

	return nil
}

func validateDate(value, path string) error {
	if value != "" && !field.IsValidDate(value) {
		return &bysquare.ValidationError{
			Message: errorMessages.Date,
			Path:    path,
		}
	}

	return nil
}

func validateFinite(value float64, path string) error {
	if math.IsNaN(value) || math.IsInf(value, 0) {
		return &bysquare.ValidationError{
			Message: errorMessages.FiniteNumber,
			Path:    path,
		}
	}

	return nil
}

// ValidateDataModel validates the complete invoice data model. The first
// field that fails is a [*bysquare.ValidationError] whose Path leads to it.
func ValidateDataModel(model DataModel) error {
	if model.DocumentType > InvoiceDocumentTypeAdvanceInvoice {
		return &bysquare.ValidationError{
			Message: errorMessages.DocumentType,
			Path:    "documentType",
		}
	}

	if err := validateRequired(model.InvoiceID, "invoiceId"); err != nil {
		return err
	}

	if err := validateRequired(model.IssueDate, "issueDate"); err != nil {
		return err
	}

	if err := validateDate(model.IssueDate, "issueDate"); err != nil {
		return err
	}

	if err := validateDate(model.TaxPointDate, "taxPointDate"); err != nil {
		return err
	}

	if err := validateRequired(model.LocalCurrencyCode, "localCurrencyCode"); err != nil {
		return err
	}

	if !currencyCodeRegex.MatchString(model.LocalCurrencyCode) {
		return &bysquare.ValidationError{
			Message: errorMessages.CurrencyCode,
			Path:    "localCurrencyCode",
		}
	}

	// Foreign currency group validation
	if err := validateFinite(model.CurrRate, "currRate"); err != nil {
		return err
	}

	if err := validateFinite(model.ReferenceCurrRate, "referenceCurrRate"); err != nil {
		return err
	}

	hasForeign := model.ForeignCurrencyCode != ""
	hasCurrRate := model.CurrRate != 0
	hasRefRate := model.ReferenceCurrRate != 0

	if hasForeign != hasCurrRate || hasForeign != hasRefRate {
		return &bysquare.ValidationError{
			Message: errorMessages.ForeignCurrencyGroup,
			Path:    "foreignCurrencyCode",
		}
	}

	if hasForeign && !currencyCodeRegex.MatchString(model.ForeignCurrencyCode) {
		return &bysquare.ValidationError{
			Message: errorMessages.CurrencyCode,
			Path:    "foreignCurrencyCode",
		}
	}

	if hasCurrRate && model.CurrRate < 0 {
		return &bysquare.ValidationError{
			Message: errorMessages.PositiveNumber,
			Path:    "currRate",
		}
	}

	if hasRefRate && model.ReferenceCurrRate < 0 {
		return &bysquare.ValidationError{
			Message: errorMessages.PositiveNumber,
			Path:    "referenceCurrRate",
		}
	}

	// Supplier party
	if err := validateRequired(model.SupplierParty.PartyName, "supplierParty.partyName"); err != nil {
		return err
	}

	if err := validateRequired(model.SupplierParty.PostalAddress.StreetName, "supplierParty.postalAddress.streetName"); err != nil {
		return err
	}

	if err := validateRequired(model.SupplierParty.PostalAddress.CityName, "supplierParty.postalAddress.cityName"); err != nil {
		return err
	}

	if err := validateRequired(model.SupplierParty.PostalAddress.PostalZone, "supplierParty.postalAddress.postalZone"); err != nil {
		return err
	}

	if err := validateRequired(model.SupplierParty.PostalAddress.Country, "supplierParty.postalAddress.country"); err != nil {
		return err
	}

	if model.SupplierParty.PostalAddress.Country != "" && !currencyCodeRegex.MatchString(model.SupplierParty.PostalAddress.Country) {
		return &bysquare.ValidationError{
			Message: errorMessages.CountryCode,
			Path:    "supplierParty.postalAddress.country",
		}
	}

	// Customer party
	if err := validateRequired(model.CustomerParty.PartyName, "customerParty.partyName"); err != nil {
		return err
	}

	// Invoice line choice: exactly one of numberOfInvoiceLines or singleInvoiceLine
	hasLineCount := model.NumberOfInvoiceLines != nil

	hasSingleLine := model.SingleInvoiceLine != nil
	if hasLineCount == hasSingleLine {
		return &bysquare.ValidationError{
			Message: errorMessages.InvoiceLineChoice,
			Path:    "numberOfInvoiceLines",
		}
	}

	if hasLineCount && *model.NumberOfInvoiceLines < 0 {
		return &bysquare.ValidationError{
			Message: errorMessages.NumberOfInvoiceLines,
			Path:    "numberOfInvoiceLines",
		}
	}

	if err := validateSingleInvoiceLine(model.SingleInvoiceLine); err != nil {
		return err
	}

	// Tax category summaries
	if len(model.TaxCategorySummaries) == 0 {
		return &bysquare.ValidationError{
			Message: errorMessages.TaxCategorySummariesEmpty,
			Path:    "taxCategorySummaries",
		}
	}

	for idx, summary := range model.TaxCategorySummaries {
		prefix := "taxCategorySummaries[" + strconv.Itoa(idx) + "]"

		if math.IsNaN(summary.ClassifiedTaxCategory) || summary.ClassifiedTaxCategory < 0 || summary.ClassifiedTaxCategory > 1 {
			return &bysquare.ValidationError{
				Message: errorMessages.ClassifiedTaxCategory,
				Path:    prefix + ".classifiedTaxCategory",
			}
		}

		if err := validateFinite(summary.TaxExclusiveAmount, prefix+".taxExclusiveAmount"); err != nil {
			return err
		}

		if err := validateFinite(summary.TaxAmount, prefix+".taxAmount"); err != nil {
			return err
		}

		if err := validateFinite(summary.AlreadyClaimedTaxExclusiveAmount, prefix+".alreadyClaimedTaxExclusiveAmount"); err != nil {
			return err
		}

		if err := validateFinite(summary.AlreadyClaimedTaxAmount, prefix+".alreadyClaimedTaxAmount"); err != nil {
			return err
		}
	}

	if err := validateFinite(model.MonetarySummary.PayableRoundingAmount, "monetarySummary.payableRoundingAmount"); err != nil {
		return err
	}

	if err := validateFinite(model.MonetarySummary.PaidDepositsAmount, "monetarySummary.paidDepositsAmount"); err != nil {
		return err
	}

	if model.PaymentMeans > maxPaymentMeans {
		return &bysquare.ValidationError{
			Message: errorMessages.PaymentMeans,
			Path:    "paymentMeans",
		}
	}

	return nil
}

// validateSingleInvoiceLine checks the optional single line: exactly one of
// the name or the EAN code, and a period given as both dates or neither.
func validateSingleInvoiceLine(line *SingleInvoiceLine) error {
	if line == nil {
		return nil
	}

	if hasName, hasEan := line.ItemName != "", line.ItemEanCode != ""; hasName == hasEan {
		return &bysquare.ValidationError{
			Message: errorMessages.ItemChoice,
			Path:    "singleInvoiceLine.itemName",
		}
	}

	if err := validateFinite(line.InvoicedQuantity, "singleInvoiceLine.invoicedQuantity"); err != nil {
		return err
	}

	hasFrom, hasTo := line.PeriodFromDate != "", line.PeriodToDate != ""
	if hasFrom != hasTo {
		return &bysquare.ValidationError{
			Message: errorMessages.PeriodDateConsistency,
			Path:    "singleInvoiceLine.periodFromDate",
		}
	}

	if !hasFrom {
		return nil
	}

	if err := validateDate(line.PeriodFromDate, "singleInvoiceLine.periodFromDate"); err != nil {
		return err
	}

	if err := validateDate(line.PeriodToDate, "singleInvoiceLine.periodToDate"); err != nil {
		return err
	}

	if line.PeriodFromDate > line.PeriodToDate {
		return &bysquare.ValidationError{
			Message: errorMessages.PeriodDateConsistency,
			Path:    "singleInvoiceLine.periodFromDate",
		}
	}

	return nil
}
