# Changelog

## [0.7.2](https://github.com/xseman/bysquare/compare/go/v0.7.1...go/v0.7.2) (2026-12-14)


### Bug Fixes

* bound Go LZMA decoder dictionary and verify CRC32 over raw bytes in TypeScript ([#182](https://github.com/xseman/bysquare/issues/182)) ([93c77a1](https://github.com/xseman/bysquare/commit/93c77a1e0c763359104c017d93d5407b09f5e951))
* emit FFI config macros, fix browser example XSS and card IDs, and correct docs ([#185](https://github.com/xseman/bysquare/issues/185)) ([1f97525](https://github.com/xseman/bysquare/commit/1f97525bbed5b0c910619ae4a8ff4661a2577e0f))
* harden invoice validation, codecs, and TypeScript CLI error handling ([#175](https://github.com/xseman/bysquare/issues/175)) ([54c50c8](https://github.com/xseman/bysquare/commit/54c50c81739f68bb400bfd2fa24f9e5dd407aff7))
* support combined payment options and align validation and deserialization across Go and TypeScript ([#183](https://github.com/xseman/bysquare/issues/183)) ([45cc400](https://github.com/xseman/bysquare/commit/45cc40046b878f9c0cfb9750d5b3fbc4f9faabd0))
* validate IBAN, BIC, currency and date the same way in Go and TypeScript ([#181](https://github.com/xseman/bysquare/issues/181)) ([9b18578](https://github.com/xseman/bysquare/commit/9b18578c47a07ca2df87ab40d74d3ebfc77d4af0))
* write zero number fields the same way in Go and TypeScript ([#180](https://github.com/xseman/bysquare/issues/180)) ([5528b8e](https://github.com/xseman/bysquare/commit/5528b8e3d5f96879366746af71753824c6a17410))

## [0.7.1](https://github.com/xseman/bysquare/compare/go/v0.7.0...go/v0.7.1) (2026-12-11)


### Bug Fixes

* **go:** harden libbysquare detect_type and expand FFI/invoice tests ([#173](https://github.com/xseman/bysquare/issues/173)) ([f9d4bae](https://github.com/xseman/bysquare/commit/f9d4baebbb50e52001819d6c5a11ef63ada8291e))

## [0.7.0](https://github.com/xseman/bysquare/compare/go/v0.6.2...go/v0.7.0) (2026-11-29)


### ⚠ BREAKING CHANGES

* **go:** remove CompressLZMA, DecompressLZMA and IsValid* left exported in pkg/bysquare since v0.5.0

### Bug Fixes

* **go:** remove leftover pkg/bysquare lzma and validations files ([#164](https://github.com/xseman/bysquare/issues/164)) ([c057b41](https://github.com/xseman/bysquare/commit/c057b41bbab3ea4a5edb6152d6178753d5977abe))
* harden header, base32hex, and short-input decoding in Go and TypeScript ([#167](https://github.com/xseman/bysquare/issues/167)) ([7bd29ea](https://github.com/xseman/bysquare/commit/7bd29eaa89da8b38d7d3b10ddee348738050315d))
* harden invoice and pay validation across TypeScript and Go ([#169](https://github.com/xseman/bysquare/issues/169)) ([c3eb44e](https://github.com/xseman/bysquare/commit/c3eb44e6f5340c0ab69eb21782b90c30ead52946))


### Documentation

* **go:** pass the config argument in the FFI memory example ([ca87f24](https://github.com/xseman/bysquare/commit/ca87f24ff6b18f0471427c6bd9fdd4a18d91780c))

## [0.6.2](https://github.com/xseman/bysquare/compare/go/v0.6.1...go/v0.6.2) (2026-11-26)


### Bug Fixes

* validate the pay currency code as 3 uppercase letters ([#160](https://github.com/xseman/bysquare/issues/160)) ([3d96c3f](https://github.com/xseman/bysquare/commit/3d96c3f9066421c1f69d70943e89691422700bdc)), closes [#159](https://github.com/xseman/bysquare/issues/159)

## [0.6.1](https://github.com/xseman/bysquare/compare/go/v0.6.0...go/v0.6.1) (2026-11-22)


### Bug Fixes

* encode the IBAN and BIC in their electronic form ([#156](https://github.com/xseman/bysquare/issues/156)) ([f77f51b](https://github.com/xseman/bysquare/commit/f77f51bbf2cf3ed1c2a96acc124484251074f857))
* keep the diacritics of the model passed to encode ([#153](https://github.com/xseman/bysquare/issues/153)) ([8547c06](https://github.com/xseman/bysquare/commit/8547c06c11efe7209eea96840c7e4c5d670f7f31))
* reject a NaN tax category and a fractional invoice line count ([#158](https://github.com/xseman/bysquare/issues/158)) ([54451bb](https://github.com/xseman/bysquare/commit/54451bb36c5c9b800ba018514228d11c8c1364b7))
* validate pay amounts and decode a blank amount as missing ([#155](https://github.com/xseman/bysquare/issues/155)) ([051238a](https://github.com/xseman/bysquare/commit/051238af9a47c87182dbf6a63ec99f304d03a5de))


### Documentation

* rename CLAUDE.md to AGENTS.md ([6dc3cdb](https://github.com/xseman/bysquare/commit/6dc3cdbeeaef4efce0940c3c12d50c826870e082))

## [0.6.0](https://github.com/xseman/bysquare/compare/go/v0.5.0...go/v0.6.0) (2026-11-03)


### ⚠ BREAKING CHANGES

* **go:** invoice.DataModel.PaymentMeans is an invoice.PaymentMean instead of a uint8. Constants and untyped literals keep working; a uint8 variable needs invoice.PaymentMean(v).

### Bug Fixes

* **go:** cap the payload length at 65535 ([335493d](https://github.com/xseman/bysquare/commit/335493d6c00e42e056a83356198de6c860033d90))
* reject non-PAY strings in pay decode ([#148](https://github.com/xseman/bysquare/issues/148)) ([5524a93](https://github.com/xseman/bysquare/commit/5524a93d0eca3798520685da6cf5b3e5aa918b5e))


### Performance Improvements

* **typescript:** update lzma1 to 0.4.0 ([#142](https://github.com/xseman/bysquare/issues/142)) ([25dba5e](https://github.com/xseman/bysquare/commit/25dba5ee4590bb5f1662d98ca55e881f34d7f14a))


### Documentation

* **go:** make the pkg.go.dev reference complete ([#147](https://github.com/xseman/bysquare/issues/147)) ([77e7bd9](https://github.com/xseman/bysquare/commit/77e7bd9a17fd140e16999b768ff89c81859a996a))
* link the official SBA specifications ([e179e79](https://github.com/xseman/bysquare/commit/e179e79edd5539c1a6b9ceaddeb5af2dec7b643d))

## [0.5.0](https://github.com/xseman/bysquare/compare/go/v0.4.0...go/v0.5.0) (2026-09-21)


### ⚠ BREAKING CHANGES

* **go:** `pay.SimplePayment` no longer carries `Type`, `StandingOrderExt` or `DirectDebitExt`; use `pay.Payment`. Renamed: `PaymentType*` → `PaymentOptions*`, `ParseBysquareHeader` → `DecodeHeader`, `BysquareHeader` → `Header`, `BySquareType` → `BysquareType`, `Crc32Checksum` → `CRC32`, `EncodeClassifierOptions` → `EncodeOptions`, `DecodeClassifierOptions` → `DecodeOptions`. Removed from the public API: `CompressLZMA`, `DecompressLZMA`, `Sanitize`, `FormatFloat*`, `ParseNumber`, `ParseFloat`, `IsValid*`, `invoice.DefaultEncodeOptions`, `pay.ErrMissingBankAccount`, and the per-package `ValidationError` types (now `bysquare.ValidationError`). `invoice.Encode` takes a value and `invoice.Decode` returns one. `BuildBysquareHeader` and `BuildPayloadLength` return an error instead of panicking.

### Features

* **go:** mirror the TypeScript API name for name ([#138](https://github.com/xseman/bysquare/issues/138)) ([6772ba1](https://github.com/xseman/bysquare/commit/6772ba17904f79aafd4667f1eab8ac9aab70ffa4))


### Documentation

* fix incorrect api, binding and download references ([eebd47a](https://github.com/xseman/bysquare/commit/eebd47ad0b79ed1e41b15b79b1db89bb48bf9180))
* split CLAUDE.md into a root router and per-implementation guides ([#141](https://github.com/xseman/bysquare/issues/141)) ([7fe186e](https://github.com/xseman/bysquare/commit/7fe186ebb3ac56f1ba6617baee3ab80d4c9e8a6b))


### Build System

* **go:** golangci-lint style gate and gofumpt ([#137](https://github.com/xseman/bysquare/issues/137)) ([bc08688](https://github.com/xseman/bysquare/commit/bc08688f36fa7088831dfff1b2e0d97391e1cf3b))

## [0.4.0](https://github.com/xseman/bysquare/compare/go/v0.3.0...go/v0.4.0) (2026-03-07)


### ⚠ BREAKING CHANGES

* implement invoice bysquare & refactor project structure ([#106](https://github.com/xseman/bysquare/issues/106))

### Features

* implement invoice bysquare & refactor project structure ([#106](https://github.com/xseman/bysquare/issues/106)) ([9b32716](https://github.com/xseman/bysquare/commit/9b32716389fd3992c205fb79ff88d7afbcb8f14c))


### Bug Fixes

* specification compliance and data integrity ([#104](https://github.com/xseman/bysquare/issues/104)) ([7ae38da](https://github.com/xseman/bysquare/commit/7ae38daf5c7c2325dc8829c3eb429cf88a266569))


### Maintenance

* **go:** improve makefile ([c82aeef](https://github.com/xseman/bysquare/commit/c82aeef31b06c0559f5567ac174cb0be6b0459de))

## [0.3.0](https://github.com/xseman/bysquare/compare/go/v0.2.0...go/v0.3.0) (2026-02-08)


### Features

* **cli:** unify & improve CLI commands, flags handling & add tests ([#101](https://github.com/xseman/bysquare/issues/101)) ([c6ab963](https://github.com/xseman/bysquare/commit/c6ab9637c9388321aa69b3fbc50071721cc394ee))
* **ffi:** add configuration options for encoding & add C# example ([#100](https://github.com/xseman/bysquare/issues/100)) ([c32c98c](https://github.com/xseman/bysquare/commit/c32c98c6309bb0395f94070098053e16df611e05))


### Bug Fixes

* **spec:** update dates formats change v1.2 ([#99](https://github.com/xseman/bysquare/issues/99)) ([c026cd0](https://github.com/xseman/bysquare/commit/c026cd0d953f573f2f26ecc448ec1aaccdbe4863))


### Documentation

* update format & link ([e24a0a3](https://github.com/xseman/bysquare/commit/e24a0a38ca464770658b54788e1f02822265a59b))


### Maintenance

* add .deb and .rpm release artifacts ([9adc037](https://github.com/xseman/bysquare/commit/9adc0376c40469396f457fbbfd32f598d44f0715))

## [0.2.0](https://github.com/xseman/bysquare/compare/go/v0.1.0...go/v0.2.0) (2026-01-21)


### Features

* support bysquare specification v1.2.0 ([#96](https://github.com/xseman/bysquare/issues/96)) ([39bfab1](https://github.com/xseman/bysquare/commit/39bfab1a0b8396fa0d5e57ef5dbf9a190ec90ddc))


### Maintenance

* **base32hex:** use standard encoding/base32 ([42aba02](https://github.com/xseman/bysquare/commit/42aba02045bafa3a8cabfd8cae2d3c8e637224c9))

## 0.1.0 (2026-01-14)


### Features

* add golang implementation & structure refactor ([#78](https://github.com/xseman/bysquare/issues/78)) ([8a76cb5](https://github.com/xseman/bysquare/commit/8a76cb5fae23826193c011b26d6e87169e9eaaee))


### Maintenance

* update release configuration ([503c308](https://github.com/xseman/bysquare/commit/503c308e934671af3786218c5918b9b539713c1a))
