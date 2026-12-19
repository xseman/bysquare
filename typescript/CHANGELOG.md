# Changelog

## [4.2.1](https://github.com/xseman/bysquare/compare/typescript/v4.2.0...typescript/v4.2.1) (2026-12-19)


### Build System

* move to Bun 1.5 and TypeScript 7.1.2 ([#186](https://github.com/xseman/bysquare/issues/186)) ([002f20e](https://github.com/xseman/bysquare/commit/002f20e40997d55807f03b4979fb7319d4759d12))

## [4.2.0](https://github.com/xseman/bysquare/compare/typescript/v4.1.4...typescript/v4.2.0) (2026-12-14)


### Features

* **typescript:** export errors, decodeHeader and decodeBase32Hex ([#184](https://github.com/xseman/bysquare/issues/184)) ([720de49](https://github.com/xseman/bysquare/commit/720de496318f094e6c642403ee8094a6ffb41a4a))


### Bug Fixes

* bound Go LZMA decoder dictionary and verify CRC32 over raw bytes in TypeScript ([#182](https://github.com/xseman/bysquare/issues/182)) ([93c77a1](https://github.com/xseman/bysquare/commit/93c77a1e0c763359104c017d93d5407b09f5e951))
* harden invoice validation, codecs, and TypeScript CLI error handling ([#175](https://github.com/xseman/bysquare/issues/175)) ([54c50c8](https://github.com/xseman/bysquare/commit/54c50c81739f68bb400bfd2fa24f9e5dd407aff7))
* support combined payment options and align validation and deserialization across Go and TypeScript ([#183](https://github.com/xseman/bysquare/issues/183)) ([45cc400](https://github.com/xseman/bysquare/commit/45cc40046b878f9c0cfb9750d5b3fbc4f9faabd0))
* validate IBAN, BIC, currency and date the same way in Go and TypeScript ([#181](https://github.com/xseman/bysquare/issues/181)) ([9b18578](https://github.com/xseman/bysquare/commit/9b18578c47a07ca2df87ab40d74d3ebfc77d4af0))
* write zero number fields the same way in Go and TypeScript ([#180](https://github.com/xseman/bysquare/issues/180)) ([5528b8e](https://github.com/xseman/bysquare/commit/5528b8e3d5f96879366746af71753824c6a17410))


### Documentation

* fix broken FFI and browser examples and TypeScript README ([#176](https://github.com/xseman/bysquare/issues/176)) ([8bb1049](https://github.com/xseman/bysquare/commit/8bb10492a18cd735c1ee0595ffadba83472b64b7))

## [4.1.4](https://github.com/xseman/bysquare/compare/typescript/v4.1.3...typescript/v4.1.4) (2026-11-29)


### Bug Fixes

* harden header, base32hex, and short-input decoding in Go and TypeScript ([#167](https://github.com/xseman/bysquare/issues/167)) ([7bd29ea](https://github.com/xseman/bysquare/commit/7bd29eaa89da8b38d7d3b10ddee348738050315d))
* harden invoice and pay validation across TypeScript and Go ([#169](https://github.com/xseman/bysquare/issues/169)) ([c3eb44e](https://github.com/xseman/bysquare/commit/c3eb44e6f5340c0ab69eb21782b90c30ead52946))
* **typescript:** read the CLI version from package.json and reject prototype keys as spec version ([#168](https://github.com/xseman/bysquare/issues/168)) ([9b88ec4](https://github.com/xseman/bysquare/commit/9b88ec42974cab16bf234bf90f4ddb8d2583927a))
* **typescript:** serialize enum key names for standing orders and direct debits ([#166](https://github.com/xseman/bysquare/issues/166)) ([468d9e1](https://github.com/xseman/bysquare/commit/468d9e1d75737a7c759b67dee8389cbcbc1e950b))

## [4.1.3](https://github.com/xseman/bysquare/compare/typescript/v4.1.2...typescript/v4.1.3) (2026-11-26)


### Bug Fixes

* validate the pay currency code as 3 uppercase letters ([#160](https://github.com/xseman/bysquare/issues/160)) ([3d96c3f](https://github.com/xseman/bysquare/commit/3d96c3f9066421c1f69d70943e89691422700bdc)), closes [#159](https://github.com/xseman/bysquare/issues/159)

## [4.1.2](https://github.com/xseman/bysquare/compare/typescript/v4.1.1...typescript/v4.1.2) (2026-11-18)


### Bug Fixes

* encode the IBAN and BIC in their electronic form ([#156](https://github.com/xseman/bysquare/issues/156)) ([f77f51b](https://github.com/xseman/bysquare/commit/f77f51bbf2cf3ed1c2a96acc124484251074f857))
* keep the diacritics of the model passed to encode ([#153](https://github.com/xseman/bysquare/issues/153)) ([8547c06](https://github.com/xseman/bysquare/commit/8547c06c11efe7209eea96840c7e4c5d670f7f31))
* reject a NaN tax category and a fractional invoice line count ([#158](https://github.com/xseman/bysquare/issues/158)) ([54451bb](https://github.com/xseman/bysquare/commit/54451bb36c5c9b800ba018514228d11c8c1364b7))
* **typescript:** decode a lowercase QR string like the Go decoder ([#157](https://github.com/xseman/bysquare/issues/157)) ([95cf67e](https://github.com/xseman/bysquare/commit/95cf67e32e19c2eb1440a6f9d40306a94060f1b9))
* **typescript:** keep encode defaults when options are partial ([#152](https://github.com/xseman/bysquare/issues/152)) ([7079847](https://github.com/xseman/bysquare/commit/7079847a24e25600aa2c5c32d6b09136f8df4c84))
* validate pay amounts and decode a blank amount as missing ([#155](https://github.com/xseman/bysquare/issues/155)) ([051238a](https://github.com/xseman/bysquare/commit/051238af9a47c87182dbf6a63ec99f304d03a5de))


### Documentation

* rename CLAUDE.md to AGENTS.md ([6dc3cdb](https://github.com/xseman/bysquare/commit/6dc3cdbeeaef4efce0940c3c12d50c826870e082))

## [4.1.1](https://github.com/xseman/bysquare/compare/typescript/v4.1.0...typescript/v4.1.1) (2026-11-03)


### Bug Fixes

* reject non-PAY strings in pay decode ([#148](https://github.com/xseman/bysquare/issues/148)) ([5524a93](https://github.com/xseman/bysquare/commit/5524a93d0eca3798520685da6cf5b3e5aa918b5e))
* **typescript:** cap the payload length at 65535 ([164ce5e](https://github.com/xseman/bysquare/commit/164ce5e986f49b4a0672100f0a3f8448eb1a8a48))


### Dependency Updates

* **typescript:** update lzma1 to 0.7.0 ([#149](https://github.com/xseman/bysquare/issues/149)) ([ea9df46](https://github.com/xseman/bysquare/commit/ea9df46e4d6a7790c6081197e3c4657fbb5f3658))


### Documentation

* link the official SBA specifications ([e179e79](https://github.com/xseman/bysquare/commit/e179e79edd5539c1a6b9ceaddeb5af2dec7b643d))

## [4.1.0](https://github.com/xseman/bysquare/compare/typescript/v4.0.2...typescript/v4.1.0) (2026-09-30)


### Performance Improvements

* **typescript:** update lzma1 to 0.4.0 ([#142](https://github.com/xseman/bysquare/issues/142)) ([25dba5e](https://github.com/xseman/bysquare/commit/25dba5ee4590bb5f1662d98ca55e881f34d7f14a))

## [4.0.2](https://github.com/xseman/bysquare/compare/typescript/v4.0.1...typescript/v4.0.2) (2026-09-22)


### Documentation

* split CLAUDE.md into a root router and per-implementation guides ([#141](https://github.com/xseman/bysquare/issues/141)) ([7fe186e](https://github.com/xseman/bysquare/commit/7fe186ebb3ac56f1ba6617baee3ab80d4c9e8a6b))


### Maintenance

* **typescript:** share the LZMA framing and the field helpers ([#139](https://github.com/xseman/bysquare/issues/139)) ([eba0646](https://github.com/xseman/bysquare/commit/eba0646b39b8c99198d3a1749462885df6b98dbb))

## [4.0.1](https://github.com/xseman/bysquare/compare/typescript/v4.0.0...typescript/v4.0.1) (2026-09-09)


### Bug Fixes

* lzma truncated payload guard ([#134](https://github.com/xseman/bysquare/issues/134)) ([12b2248](https://github.com/xseman/bysquare/commit/12b2248f7a7ee25657b98d1a3e142528d3138058))


### Documentation

* cleanup ([9e33f19](https://github.com/xseman/bysquare/commit/9e33f197bf0aac1c4cdadb99637cb18b0655f18b))
* fix incorrect api, binding and download references ([eebd47a](https://github.com/xseman/bysquare/commit/eebd47ad0b79ed1e41b15b79b1db89bb48bf9180))


### Maintenance

* **dependencies:** update lzma1 ([1ae4004](https://github.com/xseman/bysquare/commit/1ae400429639f54b4ba1dbc3a7cd3433cbf60776))
* **release:** update release workflow, package management & other improvements ([d934846](https://github.com/xseman/bysquare/commit/d934846900d6d90eeec952e389e264e4f11455de))
* revert back to package-lock.json for provenance publish ([61e7501](https://github.com/xseman/bysquare/commit/61e75015ce4387a4c1561af6a78744d4f1ef1f98))

## [4.0.0](https://github.com/xseman/bysquare/compare/typescript/v3.2.0...typescript/v4.0.0) (2026-03-07)


### ⚠ BREAKING CHANGES

* implement invoice bysquare & refactor project structure ([#106](https://github.com/xseman/bysquare/issues/106))

### Features

* implement invoice bysquare & refactor project structure ([#106](https://github.com/xseman/bysquare/issues/106)) ([9b32716](https://github.com/xseman/bysquare/commit/9b32716389fd3992c205fb79ff88d7afbcb8f14c))


### Bug Fixes

* specification compliance and data integrity ([#104](https://github.com/xseman/bysquare/issues/104)) ([7ae38da](https://github.com/xseman/bysquare/commit/7ae38daf5c7c2325dc8829c3eb429cf88a266569))


### Maintenance

* test file naming convention ([edf1917](https://github.com/xseman/bysquare/commit/edf1917339bfda7b9d07d6a12a7cdd0fdea33a2b))

## [3.2.0](https://github.com/xseman/bysquare/compare/typescript/v3.1.0...typescript/v3.2.0) (2026-02-08)


### Features

* **cli:** unify & improve CLI commands, flags handling & add tests ([#101](https://github.com/xseman/bysquare/issues/101)) ([c6ab963](https://github.com/xseman/bysquare/commit/c6ab9637c9388321aa69b3fbc50071721cc394ee))


### Bug Fixes

* **spec:** update dates formats change v1.2 ([#99](https://github.com/xseman/bysquare/issues/99)) ([c026cd0](https://github.com/xseman/bysquare/commit/c026cd0d953f573f2f26ecc448ec1aaccdbe4863))


### Documentation

* update format & link ([e24a0a3](https://github.com/xseman/bysquare/commit/e24a0a38ca464770658b54788e1f02822265a59b))

## [3.1.0](https://github.com/xseman/bysquare/compare/typescript/v3.0.0...typescript/v3.1.0) (2026-01-21)


### Features

* add golang implementation & structure refactor ([#78](https://github.com/xseman/bysquare/issues/78)) ([8a76cb5](https://github.com/xseman/bysquare/commit/8a76cb5fae23826193c011b26d6e87169e9eaaee))
* support bysquare specification v1.2.0 ([#96](https://github.com/xseman/bysquare/issues/96)) ([39bfab1](https://github.com/xseman/bysquare/commit/39bfab1a0b8396fa0d5e57ef5dbf9a190ec90ddc))

## [3.0.0](https://github.com/xseman/bysquare/compare/v2.13.3...v3.0.0) (2025-12-26)


### ⚠ BREAKING CHANGES

* improve structure & deprecated functionality ([#75](https://github.com/xseman/bysquare/issues/75))

### Documentation

* update/add visual comments ([5e64c40](https://github.com/xseman/bysquare/commit/5e64c403ce50cc02f6d37014ea3c713430ef1850))


### Maintenance

* improve structure & deprecated functionality ([#75](https://github.com/xseman/bysquare/issues/75)) ([1aaa88d](https://github.com/xseman/bysquare/commit/1aaa88d53aa4df0623da04ccd55c2f5c64cffca5))

## [2.13.3](https://github.com/xseman/bysquare/compare/v2.13.2...v2.13.3) (2025-12-10)


### Bug Fixes

* paymentDueDate serialization/deserialization specification logic ([#73](https://github.com/xseman/bysquare/issues/73)) ([8b6e5f7](https://github.com/xseman/bysquare/commit/8b6e5f7734ffc0d71fa6339077a9cd4483a0f87e))

## [2.13.2](https://github.com/xseman/bysquare/compare/v2.13.1...v2.13.2) (2025-11-04)


### Documentation

* update stylesheet paths in examples ([b8d58b9](https://github.com/xseman/bysquare/commit/b8d58b9c282d500e165afe295f64e81c61a1ca0c))


### Maintenance

* add CommonJS export mapping ([#71](https://github.com/xseman/bysquare/issues/71)) ([fee87ef](https://github.com/xseman/bysquare/commit/fee87ef525e031941f9971f50a784639d1bac067))

## [2.13.1](https://github.com/xseman/bysquare/compare/v2.13.0...v2.13.1) (2025-08-15)


### Dependency Updates

* update lzma1 to version 0.2.0 ([#67](https://github.com/xseman/bysquare/issues/67)) ([0e2a791](https://github.com/xseman/bysquare/commit/0e2a7913d85ab71f6945555f748ac5c85bb9e81c))


### Documentation

* refactor styles to use shared stylesheet ([507cdaa](https://github.com/xseman/bysquare/commit/507cdaae1c76568756f52b45f5a71f6d5653f559))
* update example styles and deps ([f6e6069](https://github.com/xseman/bysquare/commit/f6e6069112fec35bef9a7e60df2df9b4c56cd832))


### Maintenance

* add coverage PR comment workflow ([#65](https://github.com/xseman/bysquare/issues/65)) ([1c8b97f](https://github.com/xseman/bysquare/commit/1c8b97f711b88b435eccc6455a35f4567fedf62a))
* add merge request id retrieval to coverage workflow ([aea9095](https://github.com/xseman/bysquare/commit/aea9095af355cd2d19cf6bd700a25181d7d70377))
* update coverage job condition ([f1ea26b](https://github.com/xseman/bysquare/commit/f1ea26b0684e8ee02f2290440d791d818bf48872))
* update dependencies and add qol section ([#66](https://github.com/xseman/bysquare/issues/66)) ([66e1066](https://github.com/xseman/bysquare/commit/66e106663ccd8239e09328f7f4e0a102e55359ec))
* update test command to use bun run ([603920a](https://github.com/xseman/bysquare/commit/603920ad0c90f82aa4975d8ad4fca271e5ae5f7d))
* update workflows ([3a69d01](https://github.com/xseman/bysquare/commit/3a69d01c902005eb7377468b8219deb7cf6ffdde))

## [2.13.0](https://github.com/xseman/bysquare/compare/v2.12.5...v2.13.0) (2025-07-27)


### Features

* **classifier:** add support for multiple month classifiers ([b047047](https://github.com/xseman/bysquare/commit/b0470475fe155c442d6723cbe79edd0fd78d70fe))


### Bug Fixes

* **ci:** update node setup in release workflow ([1f7600a](https://github.com/xseman/bysquare/commit/1f7600a703127d994f1ed18839493f686eeb6671))


### Documentation

* **types:** improve type documentation and descriptions ([81a1366](https://github.com/xseman/bysquare/commit/81a13663003c9628d3d2fa084f2aafd4fb25db18))

## [2.12.5](https://github.com/xseman/bysquare/compare/v2.12.4...v2.12.5) (2025-07-24)


### Documentation

* **examples:** cleanup ([ce1efc1](https://github.com/xseman/bysquare/commit/ce1efc18eef002fefa6ed54dea19ea2bc0088c44))
* **examples:** multi payments ([#61](https://github.com/xseman/bysquare/issues/61)) ([4ca9b4e](https://github.com/xseman/bysquare/commit/4ca9b4e0e4f19bd2c34f9e28224816dab94aabe3))


### Maintenance

* add fmt steps names, enable checks on pr ([197af85](https://github.com/xseman/bysquare/commit/197af85539e56e375af60592e35e4c714c8e7fb4))
* pull triggers on master branch ([d3b3cb3](https://github.com/xseman/bysquare/commit/d3b3cb32bac0715299771f24c18dc05ff2a67eeb))
* remove .nvmrc file ([d819c86](https://github.com/xseman/bysquare/commit/d819c86437c1c5244b295a75862194a01b6fd052))


### Testing

* add regresion data ([#59](https://github.com/xseman/bysquare/issues/59)) ([c3faa7e](https://github.com/xseman/bysquare/commit/c3faa7e6ad8fc86a0d704a558e0b91e3ff9a8d11))
* use Bun as runner and assertion , refactor test assets and data, other improvements ([#62](https://github.com/xseman/bysquare/issues/62)) ([f609a31](https://github.com/xseman/bysquare/commit/f609a315f96d5638979df980b343b3400f1648ec))

## [2.12.4](https://github.com/xseman/bysquare/compare/v2.12.3...v2.12.4) (2025-05-12)


### Bug Fixes

* LZMA compression/decompression critical issue [#55](https://github.com/xseman/bysquare/issues/55) ([#57](https://github.com/xseman/bysquare/issues/57)) ([927454b](https://github.com/xseman/bysquare/commit/927454b0095578e7a862a28ccc87d1ed77a89d8a))


### Documentation

* update README and deprecate payment helper functions ([a853c65](https://github.com/xseman/bysquare/commit/a853c65a629d4b70742a1c73b9ad9b7d8ec76c01))


### Maintenance

* update dependencies, configs & speedup tests using bun runtime ([1093f82](https://github.com/xseman/bysquare/commit/1093f8286d73b6765beb461c240f38b0627a8bb1))

## [2.12.3](https://github.com/xseman/bysquare/compare/v2.12.2...v2.12.3) (2025-03-21)


### Maintenance

* cleanup published artefacts ([5d508e0](https://github.com/xseman/bysquare/commit/5d508e0a0e426ff666bf9f9054fcf965d767baef))

## [2.12.2](https://github.com/xseman/bysquare/compare/v2.12.1...v2.12.2) (2025-03-15)


### Dependency Updates

* update typescript & scripts ([7b6abff](https://github.com/xseman/bysquare/commit/7b6abff52b9ea1be21c65ef046d74ee43804dcfe))


### Documentation

* cleanup & add PDF QR code extractor example ([ed9c7c6](https://github.com/xseman/bysquare/commit/ed9c7c64cef078aa7b1db1a1fa1004f6aa28c644))
* update examples section ([77a08da](https://github.com/xseman/bysquare/commit/77a08da1c26118aed50574e50dd6739f8374ca9c))
* update README ([576051d](https://github.com/xseman/bysquare/commit/576051d535795782b39ebf9295a4d02a4668b73d))


### Maintenance

* enums to const & other improvements ([c1f96b1](https://github.com/xseman/bysquare/commit/c1f96b1621b6abc12efdbb4448d5aa699b3ffc9c))
* update github, vscode ([692fa39](https://github.com/xseman/bysquare/commit/692fa39a8cf2cd89eb30be6f058cf8527b3dd1e5))

## [2.12.1](https://github.com/xseman/bysquare/compare/v2.12.0...v2.12.1) (2024-12-26)


### Dependency Updates

* bump deps & cleanup config ([eb827d9](https://github.com/xseman/bysquare/commit/eb827d902ec7cb5af9e2a34bd48c1ba9b9701882))


### Documentation

* update readme, examples & diagrams ([702cc30](https://github.com/xseman/bysquare/commit/702cc304c4275dc8c119c17dec0e628b9bbcdf24))


### Maintenance

* add license header ([a330084](https://github.com/xseman/bysquare/commit/a33008434ac5beeff655ed580d2f7b0f1893d970))
* **github:** add CODEOWNERS ([3d68c94](https://github.com/xseman/bysquare/commit/3d68c941c2683e0a14eb289a24403c40fdd7db23))
* update workflows & configs ([312b59d](https://github.com/xseman/bysquare/commit/312b59d2f3d95476075de8785b7a73f2842dda8b))
* update workflows & tsconfig ([9e3e6a4](https://github.com/xseman/bysquare/commit/9e3e6a4b4d3d9b3f3997b2fce824a094e59d5853))

## [2.12.0](https://github.com/xseman/bysquare/compare/v2.11.0...v2.12.0) (2024-10-17)


### Features

* add helper functions ([#48](https://github.com/xseman/bysquare/issues/48)) ([447f939](https://github.com/xseman/bysquare/commit/447f9397ff557149d8bb606c4c13382fa9e9acf6))


### Refactors

* naming, deps & fmt ([#51](https://github.com/xseman/bysquare/issues/51)) ([4f73964](https://github.com/xseman/bysquare/commit/4f73964e8193b9c5a82b2d6191b7e5e0f63685e3))


### Tests

* improve test coverage for encode.ts file ([#47](https://github.com/xseman/bysquare/issues/47)) ([d14c887](https://github.com/xseman/bysquare/commit/d14c88778de4d498be68d2a1ab402ae3030135e8))
* refactor & improve test coverage for decode.ts file ([#50](https://github.com/xseman/bysquare/issues/50)) ([6443f57](https://github.com/xseman/bysquare/commit/6443f572ce7a27c50d0a284a32299b32e03dd82b))

## [2.11.0](https://github.com/xseman/bysquare/compare/v2.10.0...v2.11.0) (2024-08-23)


### Dependency updates

* bump versions ([27a3da6](https://github.com/xseman/bysquare/commit/27a3da6ee6e92bd52c820f54dc270518e6f723c9))


### Documentation

* refactor examples ([194e280](https://github.com/xseman/bysquare/commit/194e280e61c65aca00b47dbf97a53f672b248410))
* update examples ([9382ba3](https://github.com/xseman/bysquare/commit/9382ba3d3db008d8f11cd0d6ff9e950281036fde))


### Maintenance

* bump nvmrc ([19fb2df](https://github.com/xseman/bysquare/commit/19fb2dff28496d44cd3fee8cd9f9794c5ba6cd0f))
* release 2.11.0 ([db7ec53](https://github.com/xseman/bysquare/commit/db7ec53347b59238b73203fbfac59edd0e3da025))
* update minimal node version ([bdee2e1](https://github.com/xseman/bysquare/commit/bdee2e14f60f978a7839d76d8e3ad927a998ce5a))
* update release conf ([9d3e24e](https://github.com/xseman/bysquare/commit/9d3e24ebcf49952f703eb1eb5fe40ea12250d280))


### Refactors

* remove crc32 dependency ([#45](https://github.com/xseman/bysquare/issues/45)) ([c0485a7](https://github.com/xseman/bysquare/commit/c0485a7a772b7440ddb376c8a410ed0973ed2eff))
* remove dependency (rfc4648) ([#41](https://github.com/xseman/bysquare/issues/41)) ([f419215](https://github.com/xseman/bysquare/commit/f4192151240ec4b8f1e67112ccd6026604f327b0))


### Tests

* add experimental coverage ([880eb13](https://github.com/xseman/bysquare/commit/880eb13be6a587e8c111b6bd89484feb5cd5570e))

## [2.10.0](https://github.com/xseman/bysquare/compare/v2.9.0...v2.10.0) (2024-08-20)


### Features

* add data model validation ([#43](https://github.com/xseman/bysquare/issues/43)) ([f969570](https://github.com/xseman/bysquare/commit/f9695706820308eeaf9b3dde6b97e4ad240d7c03))


### Documentation

* update examples ([f72c97c](https://github.com/xseman/bysquare/commit/f72c97c51f3077dd4f20c2c54f40cfca72386f02))


### Maintenance

* update quality checks ([af3e803](https://github.com/xseman/bysquare/commit/af3e803ae45169757da1d9caef3d76ed41f50e10))
* update release ([0363513](https://github.com/xseman/bysquare/commit/0363513bc5cf65891d1ce7a50425246f27320fab))


### Refactors

* improve naming and jsdoc ([#39](https://github.com/xseman/bysquare/issues/39)) ([d08c57c](https://github.com/xseman/bysquare/commit/d08c57c2b31c756b6762db4cd3afc45d10014054))

## [2.9.0](https://github.com/xseman/bysquare/compare/v2.8.3...v2.9.0) (2024-07-31)


### Features

* remove lodash ([#32](https://github.com/xseman/bysquare/issues/32)) ([dfb2f26](https://github.com/xseman/bysquare/commit/dfb2f26151b0bcb4dbf753e17ddd675e29c9a16a))


### Dependency updates

* bump dev ([d94fc4a](https://github.com/xseman/bysquare/commit/d94fc4a20345fad066ef120e29b4e5decead5366))


### Documentation

* add basic html example ([#36](https://github.com/xseman/bysquare/issues/36)) ([032cb7a](https://github.com/xseman/bysquare/commit/032cb7a0b4ea2a6e31044410d761c627f82844ea))
* outdated information in cli example ([#35](https://github.com/xseman/bysquare/issues/35)) ([4a0f060](https://github.com/xseman/bysquare/commit/4a0f0603b1299d1c000dbd8b6c26171c6922b565))


### Maintenance

* add release secret ([8f204bc](https://github.com/xseman/bysquare/commit/8f204bc9d486ba3d46604fe664d712513b72341c))
* cleanup release config ([309f975](https://github.com/xseman/bysquare/commit/309f9753596ac1b3d6e25c2a4253ef1b5ef90b60))
* update dprint ([70b03f6](https://github.com/xseman/bysquare/commit/70b03f6f84567b930af7c2b39a368172c358ed73))
* update release config ([3d162d3](https://github.com/xseman/bysquare/commit/3d162d3e856d76490801df5669b417296ddc5fb0))

## [2.8.3](https://github.com/xseman/bysquare/compare/v2.8.2...v2.8.3) (2024-05-22)


### Documentation

* cleanup web examples ([12b1421](https://github.com/xseman/bysquare/commit/12b14213ee9fe5fd32c9056c06b6eb6008fb262e))


### Maintenance

* cleanup release config ([4b5da25](https://github.com/xseman/bysquare/commit/4b5da253c77c61780cd2648d4949cb761e1c7e50))
* update configs ([b977962](https://github.com/xseman/bysquare/commit/b9779624a9af701d89d052badeacdba59ef4f1e8))


### Refactors

* decode ([2015d4e](https://github.com/xseman/bysquare/commit/2015d4e2e5dd498852b9d02dfca5154fa56c42e3))

## [2.8.2](https://github.com/xseman/bysquare/compare/v2.8.1...v2.8.2) (2024-03-19)


### Bug Fixes

* inlined enums in emited js ([c53101d](https://github.com/xseman/bysquare/commit/c53101d0faa02d1899f42ce9dcdbe6eff907a2f4))


### Maintenance

* update release sections ([a6c6608](https://github.com/xseman/bysquare/commit/a6c6608e90251c1c3194cf0f5362af0a3e0d5734))

## [2.8.1](https://github.com/xseman/bysquare/compare/v2.8.0...v2.8.1) (2024-03-16)


### Documentation

* cleanup ([c1a2a2f](https://github.com/xseman/bysquare/commit/c1a2a2fb1e8e4188388856dbdba75e6d51a8207d))
* mention nodejs support & cleanup ([bcd06b5](https://github.com/xseman/bysquare/commit/bcd06b5af6d59a2de500ebf703cfd204c1633f76))
* platform support ([9d1bda9](https://github.com/xseman/bysquare/commit/9d1bda942f5f86b0fdcc75ef1b01451869e7fa4f))


### Maintenance

* **ci:** update inactive issues ([d5a2676](https://github.com/xseman/bysquare/commit/d5a267634602e389c815f57d04804fad65ef9300))
* **deps:** update node types ([a7cea81](https://github.com/xseman/bysquare/commit/a7cea81f38449c79ead92ab5ed6b4b85cdacb484))
* **deps:** update release ([4698324](https://github.com/xseman/bysquare/commit/469832474eb558af755e9b583ef101e1e2ebf0be))
* **deps:** update typescript, switch tsx for ts-node ([d7dca11](https://github.com/xseman/bysquare/commit/d7dca11ace5e49aac61b53da58094cd9856e7476))
* **fix:** message variable, exempt label ([c27fc7d](https://github.com/xseman/bysquare/commit/c27fc7db89d0e2ebdab2ee08c2c430bb22f0ddb2))
* update configs ([614d6c0](https://github.com/xseman/bysquare/commit/614d6c00b3d2fcb5a2743d2134554e389463e09d))
* update configs & formatting ([77a898a](https://github.com/xseman/bysquare/commit/77a898a75bb62fa1cf973af604f16576566cece5))
* update deps ([82513a1](https://github.com/xseman/bysquare/commit/82513a1439dfe2f832f24dd6a0999d07b9092df9))
* update tsconfig ([1167cca](https://github.com/xseman/bysquare/commit/1167ccaeb8277b2e6db0d230644a09737f25c96a))


### Refactors

* tests ([68d77a7](https://github.com/xseman/bysquare/commit/68d77a76cbd0bf334b25ca861e56165bddc6968f))


### Styles

* apply fmt ([a09641d](https://github.com/xseman/bysquare/commit/a09641d0343328c4dee16ce7a776d4660ae6dab9))

## [2.8.0](https://github.com/xseman/bysquare/compare/v2.7.0...v2.8.0) (2023-10-23)


### Features

* **cli:** encode jsonl ([6694495](https://github.com/xseman/bysquare/commit/669449522634659920f1811e6f731db0a695e163))
* **cli:** encode multiple files ([d70b611](https://github.com/xseman/bysquare/commit/d70b611c8e0a01dc3cd5b0a3783fe3b2b30ed54d))


### Bug Fixes

* export new functions naming ([e945b3a](https://github.com/xseman/bysquare/commit/e945b3a188c76cf75fba1d4b64c7b72402299b1e))

## [2.7.1](https://github.com/xseman/bysquare/compare/v2.7.0...v2.7.1) (2023-10-21)


### Bug Fixes

* export new functions naming ([e945b3a](https://github.com/xseman/bysquare/commit/e945b3a188c76cf75fba1d4b64c7b72402299b1e))

## [2.7.0](https://github.com/xseman/bysquare/compare/v2.6.0...v2.7.0) (2023-10-21)


### Features

* more consistent naming ([cf841d6](https://github.com/xseman/bysquare/commit/cf841d621e6245b70f545d57a504f4515debd4e9))
