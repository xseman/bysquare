<h1 align="center">bysquare</h1>

<p align="center">
	"PAY by square" is a national standard for QR code payments that was adopted by
	the Slovak Banking Association in 2013. It is incorporated into a variety of
	invoices, reminders and other payment regulations.
</p>

<div align="center">

[Features](#features) •
[Installation](#installation) •
[Usage](#usage) •
[CLI](#cli) •
[FFI](#ffi-usage)

</div>

## Features

- PAY by square encoding and decoding, per the
  [1.2.0 specification](https://www.sbaonline.sk/wp-content/uploads/2020/03/bysquare-PAYspecifications-1.2.0.pdf)
  ([all versions](https://www.sbaonline.sk/projekt/projekty-z-oblasti-platobnych-sluzieb/))
- Invoice by square encoding and decoding
- Auto-detection of BySquare type from QR data
- CLI tooling with pay and invoice subcommands
- Compatible with Slovak banking apps
- C-compatible FFI for Java, PHP, Python and other languages

> **Note:** The implementation is based on the TypeScript version, which since
> v3 is considered stable and specification-complete.\
> The Go version is still pre-v1, so limited breaking changes may occur as the
> API stabilizes. Only necessary adjustments and bug fixes will be introduced.

## Installation

### Module

```bash
go get github.com/xseman/bysquare/go@latest
```

### CLI

```bash
go install github.com/xseman/bysquare/go/cmd/bysquare@latest
```

Or download pre-built binaries from [GitHub Releases](https://github.com/xseman/bysquare/releases).

> **Note:** Go and TypeScript are released independently from this repository,
> so `releases/latest` may point at a TypeScript release with no Go assets.
> Use the tagged URL below, with the Go release you want in place of the
> version.

<!-- x-release-please-start-version -->

#### Standalone Binaries

```bash
BASE=https://github.com/xseman/bysquare/releases/download/go/v0.7.1

# Linux AMD64
curl -LO ${BASE}/bysquare-linux-amd64
chmod +x bysquare-linux-amd64
sudo mv bysquare-linux-amd64 /usr/local/bin/bysquare

# macOS ARM64
curl -LO ${BASE}/bysquare-darwin-arm64
chmod +x bysquare-darwin-arm64
sudo mv bysquare-darwin-arm64 /usr/local/bin/bysquare

# Windows AMD64
curl -LO ${BASE}/bysquare-windows-amd64.exe
```

Every binary is listed in the release's `CHECKSUMS.txt`.

### FFI Shared Library

Download platform-specific shared libraries from [GitHub Releases](https://github.com/xseman/bysquare/releases).
Each library ships with a matching C header (`libbysquare-<os>-<arch>.h`).

```bash
BASE=https://github.com/xseman/bysquare/releases/download/go/v0.7.1

# Linux
curl -LO ${BASE}/libbysquare-linux-amd64.so
curl -LO ${BASE}/libbysquare-linux-amd64.h

# macOS
curl -LO ${BASE}/libbysquare-darwin-arm64.dylib
curl -LO ${BASE}/libbysquare-darwin-arm64.h
```

```powershell
# Windows
$base = "https://github.com/xseman/bysquare/releases/download/go/v0.7.1"
Invoke-WebRequest -Uri "$base/libbysquare-windows-amd64.dll" -OutFile "libbysquare.dll"
```

<!-- x-release-please-end -->

## Usage

The API reference, with runnable examples, is on
[pkg.go.dev](https://pkg.go.dev/github.com/xseman/bysquare/go/pkg/bysquare/pay).
See [`pkg/bysquare/pay/types.go`](pkg/bysquare/pay/types.go) and
[`pkg/bysquare/invoice/types.go`](pkg/bysquare/invoice/types.go) for complete
type definitions.

### Library

#### PAY by square

```go
package main

import (
	"fmt"
	"log"

	"github.com/xseman/bysquare/go/pkg/bysquare/pay"
)

func main() {
	// Create payment data
	payment := pay.DataModel{
		Payments: []pay.Payment{
			{
				Type: pay.PaymentOptionsPaymentOrder,
				SimplePayment: pay.SimplePayment{
					Amount:         123.45,
					CurrencyCode:   pay.CurrencyEUR,
					VariableSymbol: "987654",
					Beneficiary:    pay.Beneficiary{Name: "John Doe"},
					BankAccounts: []pay.BankAccount{
						{IBAN: "SK9611000000002918599669"},
					},
				},
			},
		},
	}

	// Encode to QR string
	qr, err := pay.Encode(payment)
	if err != nil {
		log.Fatal(err)
	}
	fmt.Printf("QR String: %s\n", qr)

	// Decode QR string
	decoded, err := pay.Decode(qr)
	if err != nil {
		log.Fatal(err)
	}
	fmt.Printf("Amount: %.2f %s\n", decoded.Payments[0].Amount, decoded.Payments[0].CurrencyCode)
}
```

To customize encoding, pass `pay.EncodeOptions` (options replace defaults as a whole, so set every field). Some Slovak banking apps have defects with the default v1.2.0 header (see [#133](https://github.com/xseman/bysquare/issues/133)); passing `bysquare.Version100` writes a v1.0.0 header while keeping beneficiary fields:

```go
qr, err := pay.Encode(payment, pay.EncodeOptions{
	Deburr:   true,
	Validate: true,
	Version:  bysquare.Version100,
})
```

#### Invoice by square

```go
package main

import (
	"fmt"
	"log"

	"github.com/xseman/bysquare/go/pkg/bysquare/invoice"
)

func main() {
	numLines := 5
	model := invoice.DataModel{
		DocumentType:      invoice.InvoiceDocumentTypeInvoice,
		InvoiceID:         "INV-2025-001",
		IssueDate:         "20250101",
		LocalCurrencyCode: "EUR",
		SupplierParty: invoice.SupplierParty{
			Party: invoice.Party{PartyName: "Supplier s.r.o."},
			PostalAddress: invoice.PostalAddress{
				StreetName: "Main Street 1",
				CityName:   "Bratislava",
				PostalZone: "81101",
				Country:    "SVK",
			},
		},
		CustomerParty: invoice.CustomerParty{
			Party: invoice.Party{PartyName: "Customer a.s."},
		},
		NumberOfInvoiceLines: &numLines,
		TaxCategorySummaries: []invoice.TaxCategorySummary{
			{
				ClassifiedTaxCategory: 0.2,
				TaxExclusiveAmount:    1000,
				TaxAmount:             200,
			},
		},
		MonetarySummary: invoice.MonetarySummary{},
	}

	qr, err := invoice.Encode(model)
	if err != nil {
		log.Fatal(err)
	}
	fmt.Printf("QR String: %s\n", qr)
}
```

### CLI

#### PAY Encode

Encode JSON or JSONL data from files and print the corresponding QR code.

```bash
bysquare pay encode payment.json
bysquare pay encode file1.json file2.json...
bysquare pay encode file.jsonl
```

Encode from stdin:

```bash
echo '{"payments":[{"type":1,"amount":123.45,"currencyCode":"EUR","bankAccounts":[{"iban":"SK9611000000002918599669"}],"beneficiary":{"name":"John Doe"}}]}' | bysquare pay encode -
```

#### PAY Decode

Decode the specified QR code string and print the corresponding JSON data.

```bash
bysquare pay decode "00D80..."
bysquare pay decode qr.txt
```

#### Invoice Encode

```bash
bysquare invoice encode invoice.json
```

#### Invoice Decode

```bash
bysquare invoice decode "20084..."
```

#### Auto-detect Decode

Automatically detects the BySquare type (PAY or Invoice) from the header and
decodes accordingly.

```bash
bysquare decode "00D80..."
```

### FFI Usage

**C Function Signatures:**

```c
// PAY by square
// config: bitflags, or -1 for defaults (deburr + validate + v1.2.0)
char* bysquare_pay_encode(char* jsonData, int config);
char* bysquare_pay_decode(char* qrString);

// Invoice by square
// config: bitflags, or -1 for defaults (validate + v1.0.0, no deburr)
char* bysquare_invoice_encode(char* jsonData, int config);
char* bysquare_invoice_decode(char* qrString);

// Auto-detect type from QR header (returns 0=pay, 1=invoice, -1=error)
int bysquare_detect_type(char* qrString);

// Free memory allocated by library
void bysquare_free(char* ptr);

// Get library version
char* bysquare_version(void);
```

**Memory Management:**

Always call `bysquare_free()` on strings returned by encode, decode, and `bysquare_version()`, including `ERROR:` strings, to prevent memory leaks:

```python
result = lib.bysquare_pay_encode(data, -1)
# Use result...
lib.bysquare_free(result)  # Important!
```

See detailed examples in [`../examples/ffi/`](../examples/ffi/):

- **Java**: [`../examples/ffi/java/`](../examples/ffi/java/)
- **C#**: [`../examples/ffi/csharp/`](../examples/ffi/csharp/)
- **PHP**: [`../examples/ffi/php/`](../examples/ffi/php/)
- **Python**: [`../examples/ffi/python/`](../examples/ffi/python/)
- **Swift**: [`../examples/ffi/swift/`](../examples/ffi/swift/)
- **Dart**: [`../examples/ffi/dart/`](../examples/ffi/dart/)

## Development

```sh
make build              # bin/bysquare
make build-ffi          # the C shared library, needs cgo
make test               # go vet + go test -race ./...
make lint               # golangci-lint, config in .golangci.yml
make fmt                # gofumpt
make cover              # coverage report
```

`AGENTS.md` maps the packages and states the conventions, for people and
agents alike.
