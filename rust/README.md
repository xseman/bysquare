<h1 align="center">bysquare (Rust)</h1>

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
[Development](#development)

</div>

## Features

- Pure Rust with `#![forbid(unsafe_code)]` and no native C dependencies
- PAY by square encoding and decoding, per the
  [1.2.0 specification](https://www.sbaonline.sk/wp-content/uploads/2020/03/bysquare-PAYspecifications-1.2.0.pdf)
  ([all versions](https://www.sbaonline.sk/projekt/projekty-z-oblasti-platobnych-sluzieb/))
- Invoice by square encoding and decoding
- Auto-detection of BySquare type from QR data
- CLI binary with `pay`, `invoice`, and `decode` subcommands
- Wire-format compatible with the TypeScript and Go implementations and Slovak banking apps

## Installation

### Library

```bash
cargo add bysquare
```

### CLI

```bash
cargo install bysquare
```

Or build from source:

```bash
cd rust
make build
./target/release/bysquare version
```

<!-- x-release-please-start-version -->

#### Standalone Binaries

```bash
BASE=https://github.com/xseman/bysquare/releases/download/rust/v0.1.0

# Linux x86_64
curl -LO ${BASE}/rust-bysquare-linux-amd64
chmod +x rust-bysquare-linux-amd64
sudo mv rust-bysquare-linux-amd64 /usr/local/bin/bysquare

# macOS ARM64
curl -LO ${BASE}/rust-bysquare-darwin-arm64
chmod +x rust-bysquare-darwin-arm64
sudo mv rust-bysquare-darwin-arm64 /usr/local/bin/bysquare

# Windows x86_64
curl -LO ${BASE}/rust-bysquare-windows-amd64.exe
```

<!-- x-release-please-end -->

## Usage

### Library

#### PAY by square

```rust
use bysquare::pay::{
    self, BankAccount, Beneficiary, DataModel, Payment, PaymentOptions, currency,
};

fn main() -> bysquare::Result<()> {
    let model = DataModel {
        payments: vec![Payment {
            r#type: PaymentOptions::PAYMENT_ORDER,
            amount: 123.45,
            currency_code: currency::EUR.to_owned(),
            variable_symbol: "987654".to_owned(),
            beneficiary: Beneficiary {
                name: "John Doe".to_owned(),
                ..Beneficiary::default()
            },
            bank_accounts: vec![BankAccount {
                iban: "SK9611000000002918599669".to_owned(),
                bic: String::new(),
            }],
            ..Payment::default()
        }],
        ..DataModel::default()
    };

    let qr = pay::encode(&model)?;
    println!("QR String: {qr}");

    let decoded = pay::decode(&qr)?;
    println!(
        "Amount: {:.2} {}",
        decoded.payments[0].amount, decoded.payments[0].currency_code
    );

    Ok(())
}
```

#### Invoice by square

```rust
use bysquare::invoice::{
    self, CustomerParty, DataModel, InvoiceDocumentType, Party, PostalAddress,
    SupplierParty, TaxCategorySummary,
};

fn main() -> bysquare::Result<()> {
    let model = DataModel {
        document_type: InvoiceDocumentType::INVOICE,
        invoice_id: "INV-2025-001".to_owned(),
        issue_date: "20250101".to_owned(),
        local_currency_code: "EUR".to_owned(),
        supplier_party: SupplierParty {
            party: Party {
                party_name: "Supplier s.r.o.".to_owned(),
                ..Party::default()
            },
            postal_address: PostalAddress {
                street_name: "Main Street 1".to_owned(),
                city_name: "Bratislava".to_owned(),
                postal_zone: "81101".to_owned(),
                country: "SVK".to_owned(),
                ..PostalAddress::default()
            },
            contact: None,
        },
        customer_party: CustomerParty {
            party: Party {
                party_name: "Customer a.s.".to_owned(),
                ..Party::default()
            },
            ..CustomerParty::default()
        },
        number_of_invoice_lines: Some(5),
        tax_category_summaries: vec![TaxCategorySummary {
            classified_tax_category: 0.2,
            tax_exclusive_amount: 1000.0,
            tax_amount: 200.0,
            ..TaxCategorySummary::default()
        }],
        ..DataModel::default()
    };

    let qr = invoice::encode(&model)?;
    println!("QR String: {qr}");

    Ok(())
}
```

### CLI

The CLI exposes the same commands and flags as the TypeScript and Go CLIs:

```bash
# PAY: Encode JSON or JSONL
bysquare pay encode payment.json
bysquare pay encode file1.json file2.json
bysquare pay encode payments.jsonl

# PAY: Encode from stdin
echo '{"payments":[{"type":1,"amount":123.45,"currencyCode":"EUR","bankAccounts":[{"iban":"SK9611000000002918599669"}],"beneficiary":{"name":"John Doe"}}]}' | bysquare pay encode -

# PAY: Decode QR string or file
bysquare pay decode "0804O000..."
bysquare pay decode qr.txt

# Invoice: Encode / Decode
bysquare invoice encode invoice.json
bysquare invoice decode "20018080..."

# Auto-detect and decode any BySquare QR string
bysquare decode "0804O000..."

# Print version
bysquare version
```

## Development

```sh
make build      # release CLI binary (target/release/bysquare)
make test       # unit, integration, and doc tests
make lint       # cargo clippy --all-targets -- -D warnings
make fmt        # cargo fmt --all
make fmt-check  # cargo fmt --all -- --check
make doc        # rustdoc check
make quality    # fmt-check + lint + test + doc
```

`AGENTS.md` maps the modules and conventions for contributors and agents.
