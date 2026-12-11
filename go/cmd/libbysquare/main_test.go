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

func TestPayEncodeDecode(t *testing.T) {
	qr := payEncode([]byte(samplePayJSON), -1)

	if strings.HasPrefix(qr, "ERROR:") {
		t.Fatalf("payEncode() error: %s", qr)
	}

	decodedJSON := payDecode(qr)

	if strings.HasPrefix(decodedJSON, "ERROR:") {
		t.Fatalf("payDecode() error: %s", decodedJSON)
	}

	var decoded pay.DataModel
	if err := json.Unmarshal([]byte(decodedJSON), &decoded); err != nil {
		t.Fatalf("invalid decoded JSON: %v", err)
	}

	if decoded.Payments[0].Beneficiary.Name != "Jan Novak" {
		t.Errorf("deburr default: got %q, want %q", decoded.Payments[0].Beneficiary.Name, "Jan Novak")
	}

	qrNoDeburr := payEncode([]byte(samplePayJSON), (int(bysquare.Version110)<<VersionShift)|FlagValidate)

	if strings.HasPrefix(qrNoDeburr, "ERROR:") {
		t.Fatalf("payEncode(custom) error: %s", qrNoDeburr)
	}

	raw, err := bysquare.DecodeBase32Hex(qrNoDeburr, true)
	if err != nil {
		t.Fatalf("DecodeBase32Hex() error: %v", err)
	}

	if got := bysquare.DecodeHeader(raw).Version; got != uint8(bysquare.Version110) {
		t.Errorf("header version: got %d, want %d", got, bysquare.Version110)
	}
}

func TestPayEncodeDecodeErrors(t *testing.T) {
	if got := payEncode([]byte("{invalid"), -1); !strings.HasPrefix(got, "ERROR:JSON parse error:") {
		t.Errorf("invalid JSON: got %q", got)
	}

	badIBAN := strings.ReplaceAll(samplePayJSON, "SK9611000000002918599669", "INVALID")
	if got := payEncode([]byte(badIBAN), -1); !strings.HasPrefix(got, "ERROR:Invalid IBAN.") {
		t.Errorf("invalid IBAN: got %q", got)
	}

	if got := payDecode("!!!INVALID!!!"); !strings.HasPrefix(got, "ERROR:") {
		t.Errorf("invalid QR: got %q", got)
	}
}

func TestInvoiceEncodeDecode(t *testing.T) {
	qr := invoiceEncode([]byte(sampleInvoiceJSON), -1)

	if strings.HasPrefix(qr, "ERROR:") {
		t.Fatalf("invoiceEncode() error: %s", qr)
	}

	decodedJSON := invoiceDecode(qr)

	if strings.HasPrefix(decodedJSON, "ERROR:") {
		t.Fatalf("invoiceDecode() error: %s", decodedJSON)
	}

	var decoded invoice.DataModel
	if err := json.Unmarshal([]byte(decodedJSON), &decoded); err != nil {
		t.Fatalf("invalid decoded JSON: %v", err)
	}

	if decoded.InvoiceID != "FV2024001" {
		t.Errorf("InvoiceID: got %q, want %q", decoded.InvoiceID, "FV2024001")
	}

	if got := invoiceEncode([]byte("{invalid"), -1); !strings.HasPrefix(got, "ERROR:JSON parse error:") {
		t.Errorf("invalid JSON: got %q", got)
	}

	if got := invoiceDecode("!!!INVALID!!!"); !strings.HasPrefix(got, "ERROR:") {
		t.Errorf("invalid QR: got %q", got)
	}
}

func TestDetectType(t *testing.T) {
	payQR := payEncode([]byte(samplePayJSON), -1)
	invQR := invoiceEncode([]byte(sampleInvoiceJSON), -1)
	unknownQR := bysquare.EncodeBase32Hex([]byte{0x20, 0x00, 0x00, 0x00}, false)

	tests := []struct {
		name  string
		input string
		want  int
	}{
		{"pay", payQR, 0},
		{"invoice", invQR, 1},
		{"unsupported type nibble", unknownQR, -1},
		{"empty", "", -1},
		{"short", "00", -1},
		{"invalid base32hex", "!!!", -1},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			if got := detectType(tt.input); got != tt.want {
				t.Errorf("detectType(%q) = %d, want %d", tt.input, got, tt.want)
			}
		})
	}
}
