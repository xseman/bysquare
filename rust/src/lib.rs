//! Slovak PAY by square and Invoice by square QR code encoder and decoder.
//!
//! The [`pay`] module implements PAY by square (`bysquareType = 0x00`) and
//! the [`invoice`] module implements Invoice by square (`bysquareType = 0x01`).
//! Shared framing primitives ([`build_bysquare_header`], [`decode_header`],
//! [`encode_base32hex`], [`decode_base32hex`], [`crc32`], [`deburr`],
//! [`encode_options`], [`decode_options`]) and error types live at the crate
//! root, mirroring the TypeScript and Go implementations.

mod base32hex;
mod classifier;
mod crc32;
mod deburr;
mod errors;
mod field;
mod header;
mod lzma;
mod types;

pub mod invoice;
pub mod pay;

pub use base32hex::{decode_base32hex, encode_base32hex};
pub use classifier::{decode_options, encode_options};
pub use crc32::crc32;
pub use deburr::deburr;
pub use errors::{
    DecodeError, EncodeError, Error, ExtensionValue, Result, ValidationError, decode_error_message,
    encode_error_message,
};
pub use header::{
    Header, MAX_COMPRESSED_SIZE, add_checksum, build_bysquare_header, build_payload_length,
    decode_header,
};
pub use types::Version;
