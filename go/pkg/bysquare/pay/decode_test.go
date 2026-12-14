package pay

import (
	"errors"
	"reflect"
	"testing"

	"github.com/xseman/bysquare/go/pkg/bysquare"
)

func TestDecodeSimplePayment(t *testing.T) {
	qr := "0804Q000AEM958SPQK31JJFA00H0OBFGMH6PKV0OQSNQPQK5K2BATU8DV6PA0G2P9U05QCF640MRVMTLLI3OJ8CEGOUEP5GR3LIJ4C0A8ERUI3JHM3VTNG00"

	model, err := Decode(qr)
	if err != nil {
		t.Fatalf("Decode() error: %v", err)
	}

	if model.InvoiceID != "random-id" {
		t.Errorf("expected InvoiceID 'random-id', got %q", model.InvoiceID)
	}

	if len(model.Payments) != 1 {
		t.Fatalf("expected 1 payment, got %d", len(model.Payments))
	}

	payment := model.Payments[0]
	if payment.Amount != 100 {
		t.Errorf("expected Amount 100, got %v", payment.Amount)
	}

	if payment.VariableSymbol != "123" {
		t.Errorf("expected VariableSymbol '123', got %q", payment.VariableSymbol)
	}

	if len(payment.BankAccounts) != 1 {
		t.Fatalf("expected 1 bank account, got %d", len(payment.BankAccounts))
	}

	if payment.BankAccounts[0].IBAN != "SK9611000000002918599669" {
		t.Errorf("expected IBAN 'SK9611000000002918599669', got %q", payment.BankAccounts[0].IBAN)
	}
}

func TestDecodeInvalidInput(t *testing.T) {
	tests := []struct {
		name  string
		input string
	}{
		{"empty string", ""},
		{"too short", "00"},
		{"invalid base32hex", "!!!INVALID!!!"},
		{"garbage data", "ZZZZZZZZZZZZZZZZZZZZ"},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			_, err := Decode(tt.input)
			if err == nil {
				t.Errorf("expected error for input %q", tt.input)
			}
		})
	}
}

func TestDecodeRejectsInvoice(t *testing.T) {
	invoiceQR := "2008S0000E4LKHQ2Q9GQ0DNPQMAV4I7T91RJQ2VG54K9T4EEJ24LN3N0B5QID4GU73MIBGC0RJ5IG06RVJVI4QN8INSRF0AP329INGSSGE1HRMQ3DNG4F18LFT24MNRHU2EGUR1JTIIMVLP1SEEC8PDBG5V5PSSHRC5AR41CMMRMO58TNR0CNP1SL15USQUOQF00"

	_, err := Decode(invoiceQR)

	var decodeErr *bysquare.DecodeError
	if !errors.As(err, &decodeErr) || decodeErr.Message != "Expected bysquareType 0 (PAY), got 1" {
		t.Errorf("got %v, want DecodeError for bysquareType 1", err)
	}
}

func TestRoundTrip(t *testing.T) {
	tests := []struct {
		name  string
		model DataModel
	}{
		{
			name: "payment order",
			model: DataModel{
				InvoiceID: "test-roundtrip",
				Payments: []Payment{{
					Type: PaymentOptionsPaymentOrder,
					SimplePayment: SimplePayment{
						Amount:         123.45,
						CurrencyCode:   CurrencyEUR,
						VariableSymbol: "456789",
						PaymentNote:    "Test payment",
						BankAccounts: []BankAccount{
							{IBAN: "SK9611000000002918599669"},
						},
						Beneficiary: Beneficiary{
							Name:   "Test Beneficiary",
							Street: "Main Street 1",
							City:   "Bratislava",
						},
					},
				}},
			},
		},
		{
			name: "standing order",
			model: DataModel{
				Payments: []Payment{{
					Type: PaymentOptionsStandingOrder,
					SimplePayment: SimplePayment{
						Amount:       50,
						CurrencyCode: CurrencyEUR,
						BankAccounts: []BankAccount{
							{IBAN: "SK9611000000002918599669"},
						},
						Beneficiary: Beneficiary{Name: "Test"},
					},
					Day:         15,
					Month:       1,
					Periodicity: PeriodicityMonthly,
					LastDate:    "20251231",
				}},
			},
		},
		{
			name: "direct debit",
			model: DataModel{
				Payments: []Payment{{
					Type: PaymentOptionsDirectDebit,
					SimplePayment: SimplePayment{
						Amount:       200,
						CurrencyCode: CurrencyEUR,
						BankAccounts: []BankAccount{
							{IBAN: "SK9611000000002918599669"},
						},
						Beneficiary: Beneficiary{Name: "Test"},
					},
					DirectDebitScheme: 1,
					DirectDebitType:   0,
					MandateID:         "MANDATE-1",
					CreditorID:        "CRED-1",
					MaxAmount:         500,
				}},
			},
		},
		{
			name: "combined payment order and standing order",
			model: DataModel{
				Payments: []Payment{{
					Type: PaymentOptionsPaymentOrder | PaymentOptionsStandingOrder,
					SimplePayment: SimplePayment{
						Amount:       50,
						CurrencyCode: CurrencyEUR,
						BankAccounts: []BankAccount{
							{IBAN: "SK9611000000002918599669"},
						},
						Beneficiary: Beneficiary{Name: "Test"},
					},
					Day:         15,
					Month:       MonthJanuary,
					Periodicity: PeriodicityMonthly,
					LastDate:    "20251231",
				}},
			},
		},
		{
			name: "combined payment order and direct debit",
			model: DataModel{
				Payments: []Payment{{
					Type: PaymentOptionsPaymentOrder | PaymentOptionsDirectDebit,
					SimplePayment: SimplePayment{
						Amount:       75,
						CurrencyCode: CurrencyEUR,
						BankAccounts: []BankAccount{
							{IBAN: "SK9611000000002918599669"},
						},
						Beneficiary: Beneficiary{Name: "Test"},
					},
					DirectDebitScheme: DirectDebitSchemeSepa,
					DirectDebitType:   DirectDebitTypeRecurrent,
					MandateID:         "MANDATE-2",
					CreditorID:        "CRED-2",
					MaxAmount:         250,
					ValidTillDate:     "20261231",
				}},
			},
		},
		{
			name: "multiple bank accounts",
			model: DataModel{
				Payments: []Payment{{
					Type: PaymentOptionsPaymentOrder,
					SimplePayment: SimplePayment{
						Amount:       10,
						CurrencyCode: CurrencyEUR,
						BankAccounts: []BankAccount{
							{IBAN: "SK9611000000002918599669"},
							{IBAN: "CZ5508000000001234567899", BIC: "GIBACZPX"},
						},
						Beneficiary: Beneficiary{Name: "Test"},
					},
				}},
			},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			encoded, err := Encode(tt.model)
			if err != nil {
				t.Fatalf("Encode() error: %v", err)
			}

			decoded, err := Decode(encoded)
			if err != nil {
				t.Fatalf("Decode() error: %v", err)
			}

			if !reflect.DeepEqual(decoded, tt.model) {
				t.Errorf("round trip mismatch\n got %+v\nwant %+v", decoded, tt.model)
			}
		})
	}
}
