<h1 align="center">
	bysquare
</h1>

<p align="center">
	"PAY by square" is a national standard for QR code payments that was adopted
	by the Slovak Banking Association in 2013. It is incorporated into a variety
	of invoices, reminders and other payment regulations.
</p>

## Why

It's simple, I couldn't find any free implementation of "PAY by square"
standard, so I decided to create one and share it with the community to help
individuals and businesses to create QR codes for their invoices.

## Features

- Compatible with Slovak banking apps
- Support latest PAY by square standard (v1.2.0)
- Isomorphic Browser & Runtime-independent (Browser, Node.js, Bun, Deno)
- Compatible with any system language using C Foreign Function Interface (CFFI)

## Used by

The library runs in production for public institutions and companies in
Slovakia, see [npm](https://www.npmjs.com/package/bysquare) for download
counts. A selection of public usages:

| Project                                                             | Operator                                  | Usage                                |
| ------------------------------------------------------------------- | ----------------------------------------- | ------------------------------------ |
| [konto.bratislava.sk](https://konto.bratislava.sk)                  | City of Bratislava                        | QR codes for local tax payments      |
| [Vystav faktúru](https://vystavfakturu.sk)                          | Lumiform Design s. r. o.                  | Invoice generator                    |
| [eFaktúraPRO](https://efakturapro.sk/pay-by-square/)                | APP development s.r.o.                    | Accounting app, QR payment generator |
| [eFaktúry.sk](https://efaktury.sk/nastroje/pay-by-square/)          | od A po Zet, s.r.o.                       | Invoice and QR payment generator     |
| [Faktúra AI](https://fakturaai.sk/nastroje/pay-by-square-generator) | ContentHub s.r.o.                         | Invoicing app, QR payment generator  |
| [Kalkulix](https://kalkulix.eu/sk/financie/qr-platba)               | BOS group s. r. o.                        | QR payment calculator                |
| [TIPTECH](https://tiptech.sk/tools/qr-platba/)                      | TIPTECH s. r. o.                          | QR payment generator                 |
| [Bombovo](https://bombovo.sk)                                       | BOMBOVO, cestovná kancelária, s.r.o.      | QR payments for merchandise orders   |
| [KROK](https://mojkrok.sk)                                          | KROK – Pastoračný fond Žilinskej diecézy  | QR codes for donations               |
| [Mamateyka](https://mamateyka.sk/podporte-nas/)                     | Saleziáni don Bosca – Slovenská provincia | QR codes for donations               |
| [WE Invoice](https://jaffarsk24.github.io/WE-Invoice/)              | White Eagles & Co. s. r. o.               | Invoicing app, QR on invoices        |
| [know3D](https://www.know3d.sk)                                     | know3D s. r. o.                           | QR payments for shop orders          |

More open-source projects are listed in
[GitHub dependents](https://github.com/xseman/bysquare/network/dependents).
Using bysquare in production? Open a pull request to add your project.

## Specification Versions

The specifications, XSD schemas and
[terms of use](https://www.sbaonline.sk/wp-content/uploads/2020/03/podmienky-pouzitia-pay-by-square.pdf)
are published by the
[Slovak Banking Association](https://www.sbaonline.sk/projekt/projekty-z-oblasti-platobnych-sluzieb/).

**Pay BySquare**

| Specification                                                                                      | Valid since | TypeScript      | Go      |
| -------------------------------------------------------------------------------------------------- | ----------- | --------------- | ------- |
| [v1.1](https://www.sbaonline.sk/wp-content/uploads/2020/03/pay-by-square-specifications-1_1_0.pdf) | 2015-06-24  | v1.0.0 – v3.0.0 | v0.1.0  |
| [v1.2](https://www.sbaonline.sk/wp-content/uploads/2020/03/bysquare-PAYspecifications-1.2.0.pdf)   | 2025-10-09  | v3.1.0+         | v0.2.0+ |

**Invoice BySquare**

| Specification | TypeScript | Go      |
| ------------- | ---------- | ------- |
| none          | v4.0.0+    | v0.4.0+ |

## Implementations

This repository provides multiple language implementations of the PAY by square
standard:

- **[TypeScript](typescript/)** - Supports Browsers and any runtime Node.js, Bun, Deno
- **[Go](go/)** - Native Go implementation with CLI tool and C-compatible FFI

Both implementations are fully compatible with each other and follow the same specification.

```mermaid
flowchart LR
    TS["<b>TypeScript</b><br/>npm: bysquare"]
    GO["<b>Go</b><br/>github.com/xseman/bysquare/go"]

    TS -->|import| JS["Browser, Node.js, Bun, Deno"]
    TS -->|npm install -g| TSCLI["bysquare CLI"]

    GO -->|import| GOAPP["Go applications"]
    GO -->|release binary| GOCLI["bysquare CLI<br/>Linux, macOS, Windows"]
    GO -->|cgo| LIB["libbysquare<br/>.so, .dylib, .dll"]
    LIB -->|C FFI| FFI["Java, C#, PHP, Python, Swift, Dart"]

    classDef ts fill:#A5D8FF,stroke:#1976D2,stroke-width:1.5px,color:#1f2328
    classDef go fill:#A5EAFF,stroke:#00838F,stroke-width:1.5px,color:#1f2328
    classDef out fill:#ffffff,stroke:#d1d9e0,color:#1f2328
    class TS ts
    class GO,LIB go
    class JS,TSCLI,GOAPP,GOCLI,FFI out
```

## Using C FFI

The Go implementation provides a C-compatible Foreign Function Interface (FFI), allowing you to use the library from any language that supports C bindings.

**Available examples:**

- **[Java](examples/ffi/java/)** - Using the Foreign Function & Memory API (JDK 19+)
- **[C#](examples/ffi/csharp/)** - Using P/Invoke (`DllImport`)
- **[PHP](examples/ffi/php/)** - Using FFI extension
- **[Python](examples/ffi/python/)** - Using `ctypes`
- **[Swift](examples/ffi/swift/)** - Using Swift's C interoperability
- **[Dart](examples/ffi/dart/)** - Using `dart:ffi`

See [FFI examples](examples/ffi/) for setup and usage instructions.

## How it works

Both Pay BySquare and Invoice BySquare share the same wire format and encoding
pipeline. The only difference is in the header nibbles — `BySquareType` and
`DocType`.

**LZMA uncompressed content** (data before compression):

```mermaid
---
title: "LZMA uncompressed data"
config:
  theme: neutral
---
packet-beta
0-31: "CRC32 Checksum"
32-63: "Serialized Data"
64-95: "(variable...)"
```

**Pay BySquare**

| BySquareType | DocType | Document |
| ------------ | ------- | -------- |
| 0x00         | 0x00    | Payment  |

**Invoice BySquare**

| BySquareType | DocType | Document         |
| ------------ | ------- | ---------------- |
| 0x01         | 0x00    | Invoice          |
| 0x01         | 0x01    | Proforma Invoice |
| 0x01         | 0x02    | Credit Note      |
| 0x01         | 0x03    | Debit Note       |
| 0x01         | 0x04    | Advance Invoice  |

**QR code wire format** (bytes passed to Base32Hex encoding):

```mermaid
---
config:
  theme: neutral
---
packet-beta
0-3: "BySquareType"
4-7: "Version"
8-11: "DocType"
12-15: "Reserved"
16-31: "Data Length"
32-63: "LZMA Body"
64-95: "(variable...)"
```

**Encoding process:**

```mermaid
---
config:
  theme: neutral
  themeVariables:
    fontFamily: monospace
    fontSize: "12px"
---

flowchart TB
    subgraph Header["Header Track"]
        H_INPUT["   Header Info     "]
        BS_HEAD["  BySquare Header  "]
    end

    subgraph Payload["Payload Track"]
        P_INPUT["  Serialized Data  "]
        CRC["   CRC32 Checksum  "]
        UNCOMPRESSED["  CRC32 + Payload  "]
        D_LEN["    Data Length    "]
        LZMA_COMP[" LZMA Compression  "]
        LZMA_STRIP[" Strip LZMA Header "]
        LZMA_BODY["     LZMA Body     "]
    end

    subgraph Assemble["Assemble"]
        COMBINED["  Combined Binary  "]
    end

    subgraph Encode["Encode"]
        B32H["     Base32Hex     "]
        QR["      QR Code      "]
    end

    H_INPUT --> BS_HEAD
    P_INPUT -.-> CRC
    CRC --> UNCOMPRESSED
    P_INPUT --> UNCOMPRESSED
    UNCOMPRESSED -.-> D_LEN
    UNCOMPRESSED --> LZMA_COMP
    LZMA_COMP --> LZMA_STRIP
    LZMA_STRIP --> LZMA_BODY

    BS_HEAD --> COMBINED
    D_LEN --> COMBINED
    LZMA_BODY --> COMBINED
    COMBINED --> B32H
    B32H --> QR
```

## Related

- <https://bysquare.com/>
- <https://github.com/matusf/pay-by-square>
- <https://github.com/mattbosak/bysquare_dart>
- <https://devel.cz/otazka/qr-kod-pay-by-square>
- <https://www.vut.cz/studenti/zav-prace/detail/78439>
- <https://bsqr.co/schema/>
