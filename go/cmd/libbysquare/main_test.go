package main

import (
	"encoding/json"
	"strings"
	"testing"

	"github.com/xseman/bysquare/go/pkg/bysquare"
	"github.com/xseman/bysquare/go/pkg/bysquare/invoice"
	"github.com/xseman/bysquare/go/pkg/bysquare/pay"
)

const samplePayJSON = `{
	"invoiceId": "random-id",
	"payments": [{
		"type": 1,
		"amount": 100.0,
		"currencyCode": "EUR",
		"variableSymbol": "123",
		"paymentNote": "Faktúra",
		"bankAccounts": [{"iban": "SK9611000000002918599669"}],
		"beneficiary": {"name": "Ján Novák"}
	}]
}`

const sampleInvoiceJSON = `{
	"documentType": 0,
	"invoiceId": "FV2024001",
	"issueDate": "20240115",
	"localCurrencyCode": "EUR",
	"supplierParty": {
		"partyName": "Supplier s.r.o.",
		"postalAddress": {
			"streetName": "Hlavna",
			"cityName": "Bratislava",
			"postalZone": "81101",
			"country": "SVK"
		}
	},
	"customerParty": {"partyName": "Customer a.s."},
	"numberOfInvoiceLines": 1,
	"taxCategorySummaries": [
		{"classifiedTaxCategory": 0.2, "taxExclusiveAmount": 100, "taxAmount": 20}
	],
	"monetarySummary": {}
}`

func TestPayEncodeDecodeDefaults(t *testing.T) {
	qr := payEncode([]byte(samplePayJSON), -1)

	decodedJSON := payDecode(qr)

	var decoded pay.DataModel
	if err := json.Unmarshal([]byte(decodedJSON), &decoded); err != nil {
		t.Fatalf("payDecode(payEncode()) = %q, want JSON: %v", decodedJSON, err)
	}

	if got := decoded.Payments[0].Beneficiary.Name; got != "Jan Novak" {
		t.Errorf("Beneficiary.Name = %q, want %q", got, "Jan Novak")
	}
}

func TestPayEncodeCustomConfig(t *testing.T) {
	config := (int(bysquare.Version110) << VersionShift) | FlagValidate

	qr := payEncode([]byte(samplePayJSON), config)

	raw, err := bysquare.DecodeBase32Hex(qr, true)
	if err != nil {
		t.Fatalf("payEncode() = %q, want a QR string: %v", qr, err)
	}

	if got := bysquare.DecodeHeader(raw).Version; got != uint8(bysquare.Version110) {
		t.Errorf("header version = %d, want %d", got, bysquare.Version110)
	}
}

func TestInvoiceEncodeDecodeDefaults(t *testing.T) {
	qr := invoiceEncode([]byte(sampleInvoiceJSON), -1)

	decodedJSON := invoiceDecode(qr)

	var decoded invoice.DataModel
	if err := json.Unmarshal([]byte(decodedJSON), &decoded); err != nil {
		t.Fatalf("invoiceDecode(invoiceEncode()) = %q, want JSON: %v", decodedJSON, err)
	}

	if decoded.InvoiceID != "FV2024001" {
		t.Errorf("InvoiceID = %q, want %q", decoded.InvoiceID, "FV2024001")
	}
}

func TestErrorPrefix(t *testing.T) {
	invalidIBAN := strings.ReplaceAll(samplePayJSON, "SK9611000000002918599669", "INVALID")

	tests := []struct {
		name   string
		call   func() string
		prefix string
	}{
		{"pay invalid JSON", func() string { return payEncode([]byte("{invalid"), -1) }, "ERROR:JSON parse error:"},
		{"pay invalid IBAN", func() string { return payEncode([]byte(invalidIBAN), -1) }, "ERROR:Invalid IBAN."},
		{"pay invalid QR", func() string { return payDecode("!!!INVALID!!!") }, "ERROR:"},
		{"invoice invalid JSON", func() string { return invoiceEncode([]byte("{invalid"), -1) }, "ERROR:JSON parse error:"},
		{"invoice invalid QR", func() string { return invoiceDecode("!!!INVALID!!!") }, "ERROR:"},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got := tt.call()

			if !strings.HasPrefix(got, tt.prefix) {
				t.Errorf("got %q, want prefix %q", got, tt.prefix)
			}
		})
	}
}

func TestDetectType(t *testing.T) {
	payQR := payEncode([]byte(samplePayJSON), -1)
	invQR := invoiceEncode([]byte(sampleInvoiceJSON), -1)
	unknownQR := bysquare.EncodeBase32Hex([]byte{0x20, 0x00, 0x00, 0x00}, false)
	unsupportedVersionQR := bysquare.EncodeBase32Hex([]byte{0x03, 0x00, 0x00, 0x00}, false)
	shortHeaderOnly := bysquare.EncodeBase32Hex([]byte{0x00, 0x00}, false)

	tests := []struct {
		name  string
		input string
		want  int
	}{
		{"pay", payQR, 0},
		{"invoice", invQR, 1},
		{"unsupported type nibble", unknownQR, -1},
		{"unsupported version nibble", unsupportedVersionQR, -1},
		{"shorter than header plus length", shortHeaderOnly, -1},
		{"empty", "", -1},
		{"short", "00", -1},
		{"invalid base32hex", "!!!", -1},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got := detectType(tt.input)

			if got != tt.want {
				t.Errorf("detectType(%q) = %d, want %d", tt.input, got, tt.want)
			}
		})
	}
}
