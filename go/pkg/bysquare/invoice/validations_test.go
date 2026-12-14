package invoice

import (
	"errors"
	"math"
	"testing"

	"github.com/xseman/bysquare/go/pkg/bysquare"
)

func TestValidateDataModel(t *testing.T) {
	tests := []struct {
		name    string
		model   DataModel
		wantErr bool
	}{
		{
			name:    "valid minimal invoice",
			model:   minimalInvoice(),
			wantErr: false,
		},
		{
			name: "missing invoiceId",
			model: func() DataModel {
				m := minimalInvoice()
				m.InvoiceID = ""

				return m
			}(),
			wantErr: true,
		},
		{
			name: "missing issueDate",
			model: func() DataModel {
				m := minimalInvoice()
				m.IssueDate = ""

				return m
			}(),
			wantErr: true,
		},
		{
			name: "missing supplierParty name",
			model: func() DataModel {
				m := minimalInvoice()
				m.SupplierParty.PartyName = ""

				return m
			}(),
			wantErr: true,
		},
		{
			name: "missing customerParty name",
			model: func() DataModel {
				m := minimalInvoice()
				m.CustomerParty.PartyName = ""

				return m
			}(),
			wantErr: true,
		},
		{
			name: "both numberOfInvoiceLines and singleInvoiceLine",
			model: func() DataModel {
				m := minimalInvoice()
				m.SingleInvoiceLine = &SingleInvoiceLine{
					ItemName: "Test",
				}

				return m
			}(),
			wantErr: true,
		},
		{
			name: "empty tax categories",
			model: func() DataModel {
				m := minimalInvoice()
				m.TaxCategorySummaries = []TaxCategorySummary{}

				return m
			}(),
			wantErr: true,
		},
		{
			name: "tax category NaN",
			model: func() DataModel {
				m := minimalInvoice()
				m.TaxCategorySummaries[0].ClassifiedTaxCategory = math.NaN()

				return m
			}(),
			wantErr: true,
		},
		{
			name: "tax category out of range",
			model: func() DataModel {
				m := minimalInvoice()
				m.TaxCategorySummaries[0].ClassifiedTaxCategory = 1.5

				return m
			}(),
			wantErr: true,
		},
		{
			name: "partial foreign currency (missing rates)",
			model: func() DataModel {
				m := minimalInvoice()
				m.ForeignCurrencyCode = "USD"

				return m
			}(),
			wantErr: true,
		},
		{
			name: "valid foreign currency group",
			model: func() DataModel {
				m := minimalInvoice()
				m.ForeignCurrencyCode = "USD"
				m.CurrRate = 1.1
				m.ReferenceCurrRate = 1

				return m
			}(),
			wantErr: false,
		},
		{
			name: "single invoice line with item name",
			model: func() DataModel {
				m := minimalInvoice()
				m.NumberOfInvoiceLines = nil
				m.SingleInvoiceLine = &SingleInvoiceLine{
					ItemName: "Service",
				}

				return m
			}(),
			wantErr: false,
		},
		{
			name: "single invoice line missing both item identifiers",
			model: func() DataModel {
				m := minimalInvoice()
				m.NumberOfInvoiceLines = nil
				m.SingleInvoiceLine = &SingleInvoiceLine{}

				return m
			}(),
			wantErr: true,
		},
		{
			name: "invalid documentType",
			model: func() DataModel {
				m := minimalInvoice()
				m.DocumentType = InvoiceDocumentType(5)

				return m
			}(),
			wantErr: true,
		},
		{
			name: "currRate NaN",
			model: func() DataModel {
				m := minimalInvoice()
				m.ForeignCurrencyCode = "USD"
				m.CurrRate = math.NaN()
				m.ReferenceCurrRate = 1

				return m
			}(),
			wantErr: true,
		},
		{
			name: "referenceCurrRate Inf",
			model: func() DataModel {
				m := minimalInvoice()
				m.ForeignCurrencyCode = "USD"
				m.CurrRate = 1.1
				m.ReferenceCurrRate = math.Inf(1)

				return m
			}(),
			wantErr: true,
		},
		{
			name: "invoicedQuantity NaN",
			model: func() DataModel {
				m := minimalInvoice()
				m.NumberOfInvoiceLines = nil
				m.SingleInvoiceLine = &SingleInvoiceLine{
					ItemName:         "Service",
					InvoicedQuantity: math.NaN(),
				}

				return m
			}(),
			wantErr: true,
		},
		{
			name: "taxExclusiveAmount NaN",
			model: func() DataModel {
				m := minimalInvoice()
				m.TaxCategorySummaries[0].TaxExclusiveAmount = math.NaN()

				return m
			}(),
			wantErr: true,
		},
		{
			name: "taxAmount Inf",
			model: func() DataModel {
				m := minimalInvoice()
				m.TaxCategorySummaries[0].TaxAmount = math.Inf(1)

				return m
			}(),
			wantErr: true,
		},
		{
			name: "alreadyClaimedTaxExclusiveAmount Inf",
			model: func() DataModel {
				m := minimalInvoice()
				m.TaxCategorySummaries[0].AlreadyClaimedTaxExclusiveAmount = math.Inf(-1)

				return m
			}(),
			wantErr: true,
		},
		{
			name: "alreadyClaimedTaxAmount NaN",
			model: func() DataModel {
				m := minimalInvoice()
				m.TaxCategorySummaries[0].AlreadyClaimedTaxAmount = math.NaN()

				return m
			}(),
			wantErr: true,
		},
		{
			name: "payableRoundingAmount NaN",
			model: func() DataModel {
				m := minimalInvoice()
				m.MonetarySummary.PayableRoundingAmount = math.NaN()

				return m
			}(),
			wantErr: true,
		},
		{
			name: "paidDepositsAmount Inf",
			model: func() DataModel {
				m := minimalInvoice()
				m.MonetarySummary.PaidDepositsAmount = math.Inf(1)

				return m
			}(),
			wantErr: true,
		},
		{
			name: "invalid issueDate calendar day",
			model: func() DataModel {
				m := minimalInvoice()
				m.IssueDate = "20230229"

				return m
			}(),
			wantErr: true,
		},
		{
			name: "invalid taxPointDate",
			model: func() DataModel {
				m := minimalInvoice()
				m.TaxPointDate = "20240431"

				return m
			}(),
			wantErr: true,
		},
		{
			name: "invalid supplier country code",
			model: func() DataModel {
				m := minimalInvoice()
				m.SupplierParty.PostalAddress.Country = "sk"

				return m
			}(),
			wantErr: true,
		},
		{
			name: "negative numberOfInvoiceLines",
			model: func() DataModel {
				m := minimalInvoice()
				negative := -1
				m.NumberOfInvoiceLines = &negative

				return m
			}(),
			wantErr: true,
		},
		{
			name: "zero numberOfInvoiceLines, as the official library allows",
			model: func() DataModel {
				m := minimalInvoice()
				zero := 0
				m.NumberOfInvoiceLines = &zero

				return m
			}(),
			wantErr: false,
		},
		{
			name: "partial singleInvoiceLine period dates",
			model: func() DataModel {
				m := minimalInvoice()
				m.NumberOfInvoiceLines = nil
				m.SingleInvoiceLine = &SingleInvoiceLine{
					ItemName:       "Service",
					PeriodFromDate: "20240101",
				}

				return m
			}(),
			wantErr: true,
		},
		{
			name: "singleInvoiceLine periodFromDate after periodToDate",
			model: func() DataModel {
				m := minimalInvoice()
				m.NumberOfInvoiceLines = nil
				m.SingleInvoiceLine = &SingleInvoiceLine{
					ItemName:       "Service",
					PeriodFromDate: "20240201",
					PeriodToDate:   "20240101",
				}

				return m
			}(),
			wantErr: true,
		},
		{
			name: "negative currRate",
			model: func() DataModel {
				m := minimalInvoice()
				m.ForeignCurrencyCode = "USD"
				m.CurrRate = -1.1
				m.ReferenceCurrRate = 1

				return m
			}(),
			wantErr: true,
		},
		{
			name: "negative referenceCurrRate",
			model: func() DataModel {
				m := minimalInvoice()
				m.ForeignCurrencyCode = "USD"
				m.CurrRate = 1.1
				m.ReferenceCurrRate = -1

				return m
			}(),
			wantErr: true,
		},
		{
			name: "paymentMeans above 0x7F",
			model: func() DataModel {
				m := minimalInvoice()
				m.PaymentMeans = PaymentMean(0x80)

				return m
			}(),
			wantErr: true,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			err := ValidateDataModel(tt.model)
			if (err != nil) != tt.wantErr {
				t.Errorf("ValidateDataModel() error = %v, wantErr %v", err, tt.wantErr)
			}
		})
	}
}

func TestValidateDataModelNaNRateWithoutForeignCurrency(t *testing.T) {
	model := minimalInvoice()
	model.CurrRate = math.NaN()

	err := ValidateDataModel(model)

	var valErr *bysquare.ValidationError
	if !errors.As(err, &valErr) {
		t.Fatalf("ValidateDataModel() error = %v, want ValidationError", err)
	}

	if valErr.Path != "currRate" {
		t.Errorf("ValidationError.Path = %q, want %q", valErr.Path, "currRate")
	}
}
