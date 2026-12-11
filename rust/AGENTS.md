# bysquare (Rust)

A pure-Rust library and CLI (`#![forbid(unsafe_code)]`, MSRV 1.85). Read
`README.md` for the API; the map below says where things live.

## Commands

```sh
make build              # target/release/bysquare
make test               # cargo test --all-targets + doc tests
make lint               # cargo clippy --all-targets -- -D warnings
make fmt                # cargo fmt --all
make fmt-check          # cargo fmt --all -- --check
make doc                # RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
cargo test --test pay   # run a single integration test target
```

CI runs `fmt-check`, `lint`, `test`, `doc`, and a release build
(`.github/workflows/rust-quality.yml`).

## Layout

| Path                 | Contents                                                                    |
| -------------------- | --------------------------------------------------------------------------- |
| `src/lib.rs`         | crate root: shared codec re-exports, `pay`, and `invoice` modules           |
| `src/types.rs`       | `Version` (`V1_0_0`, `V1_1_0`, `V1_2_0`)                                    |
| `src/errors.rs`      | `Error`, `EncodeError`, `DecodeError`, `ValidationError`, standard messages |
| `src/header.rs`      | 2-byte header nibbles, payload length, CRC32 checksum framing               |
| `src/base32hex.rs`   | RFC 4648 base32hex strict and loose codec                                   |
| `src/crc32.rs`       | IEEE CRC32 checksum                                                         |
| `src/deburr.rs`      | Latin diacritic replacement and combining mark stripping                    |
| `src/classifier.rs`  | bit-flag option encoder and decoder                                         |
| `src/field.rs`       | crate-internal field sanitize, decimal formatting, IBAN/BIC/date checks     |
| `src/lzma.rs`        | crate-internal headerless LZMA1 (`lc=3, lp=0, pb=2`, 128 KiB dictionary)    |
| `src/pay/`           | PAY by square (`bysquareType = 0`): encode, decode, types, validation       |
| `src/invoice/`       | Invoice by square (`bysquareType = 1`), same shape                          |
| `src/bin/bysquare.rs` | CLI binary: `pay`, `invoice`, `decode`, `version`                          |
| `tests/`             | integration tests: `core`, `pay` (with TS/Go golden strings), `invoice`, `cli` |

## Conventions

- Pure Rust with `unsafe_code = "forbid"` in `Cargo.toml`. Keep dependencies
  minimal (`lzma-rust2` without `xz`/`lzip`/`optimization`, `crc32fast`,
  `data-encoding`, `serde`, `serde_json`).
- Public types and JSON keys mirror TypeScript and Go (`camelCase` in JSON,
  exact same error messages and field paths in `ValidationError`,
  `EncodeError`, and `DecodeError`).
- `make lint` and `make fmt-check` must stay clean. Only add targeted
  `#[allow(...)]` attributes with an inline reason (such as serde's
  `skip_serializing_if` signature requiring `&T`).
- `tests/pay.rs` pins the TypeScript golden QR strings and `tests/invoice.rs`
  pins the Forsys golden QR string. Never regenerate them to make a test pass.
- Do not edit `CHANGELOG.md`: release-please writes it from commit messages.
  Tags are `rust/vX.Y.Z`.
