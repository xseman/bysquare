//! BySquare binary header, payload length, and CRC32 checksum framing.

use std::collections::BTreeMap;

use crate::base32hex::{decode_base32hex, encode_base32hex};
use crate::crc32::crc32;
use crate::errors::{
    DecodeError, EncodeError, ExtensionValue, Result, decode_error_message, encode_error_message,
};
use crate::lzma;
use crate::types::Version;

/// One past the largest payload length a 16-bit header can describe (`2^16`).
pub const MAX_COMPRESSED_SIZE: usize = 65_536;

/// Four nibbles extracted from the first two bytes of a BySquare payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Header {
    /// BySquare type (`0` = PAY, `1` = Invoice).
    pub bysquare_type: u8,
    /// Format version (`0` = 1.0.0, `1` = 1.1.0, `2` = 1.2.0).
    pub version: u8,
    /// Document subtype within `bysquare_type`.
    pub document_type: u8,
    /// Reserved nibble (must be `0`).
    pub reserved: u8,
}

/// Builds the 2-byte BySquare header from four 4-bit nibbles (`0..=15`).
///
/// `@see 3.5.`
pub fn build_bysquare_header(
    by_square_type: u8,
    version: u8,
    document_type: u8,
    reserved: u8,
) -> Result<[u8; 2]> {
    let fields = [
        (by_square_type, encode_error_message::BY_SQUARE_TYPE),
        (version, encode_error_message::VERSION),
        (document_type, encode_error_message::DOCUMENT_TYPE),
        (reserved, encode_error_message::RESERVED),
    ];

    for (value, message) in fields {
        if value > 15 {
            let mut ext = BTreeMap::new();
            ext.insert(
                "invalidValue".to_owned(),
                ExtensionValue::Uint(u64::from(value)),
            );

            return Err(EncodeError::with_extensions(message, ext).into());
        }
    }

    Ok([
        (by_square_type << 4) | version,
        (document_type << 4) | reserved,
    ])
}

/// Extracts the four nibbles from a 2-byte header. Shorter slices read
/// missing bytes as zeros, matching the TypeScript and Go implementations.
///
/// `@see 3.5.`
pub fn decode_header(header: &[u8]) -> Header {
    let b0 = header.first().copied().unwrap_or(0);
    let b1 = header.get(1).copied().unwrap_or(0);

    Header {
        bysquare_type: b0 >> 4,
        version: b0 & 0x0F,
        document_type: b1 >> 4,
        reserved: b1 & 0x0F,
    }
}

/// Encodes the 2-byte little-endian uncompressed length of the checksummed
/// payload. Lengths at or above [`MAX_COMPRESSED_SIZE`] return an
/// [`EncodeError`].
///
/// `@see 3.9.2.`
/// `@see 3.11.`
pub fn build_payload_length(length: usize) -> Result<[u8; 2]> {
    if length >= MAX_COMPRESSED_SIZE {
        let mut ext = BTreeMap::new();
        ext.insert("actualSize".to_owned(), ExtensionValue::Uint(length as u64));
        ext.insert(
            "allowedSize".to_owned(),
            ExtensionValue::Uint(MAX_COMPRESSED_SIZE as u64),
        );

        return Err(
            EncodeError::with_extensions(encode_error_message::HEADER_DATA_SIZE, ext).into(),
        );
    }

    Ok((length as u16).to_le_bytes())
}

/// Prepends the little-endian IEEE CRC32 checksum of `tabbed_payload` to its
/// UTF-8 bytes.
///
/// `@see 3.10.`
pub fn add_checksum(tabbed_payload: &str) -> Vec<u8> {
    let mut result = Vec::with_capacity(4 + tabbed_payload.len());
    result.extend_from_slice(&crc32(tabbed_payload).to_le_bytes());
    result.extend_from_slice(tabbed_payload.as_bytes());

    result
}

/// Frames a tab-separated payload into a Base32Hex BySquare QR string:
/// CRC32 checksum, headerless LZMA1 body, 2-byte header, 2-byte payload
/// length, and unpadded Base32Hex.
pub(crate) fn encode_envelope(
    tabbed_payload: &str,
    by_square_type: u8,
    version: Version,
    document_type: u8,
) -> Result<String> {
    let payload_checked = add_checksum(tabbed_payload);

    let lzma_body = lzma::compress(&payload_checked).map_err(|err| {
        let mut ext = BTreeMap::new();
        ext.insert("error".to_owned(), ExtensionValue::String(err.to_string()));
        EncodeError::with_extensions("LZMA compression failed", ext)
    })?;

    let header = build_bysquare_header(by_square_type, version.0, document_type, 0x00)?;
    let length = build_payload_length(payload_checked.len())?;

    let mut output = Vec::with_capacity(header.len() + length.len() + lzma_body.len());
    output.extend_from_slice(&header);
    output.extend_from_slice(&length);
    output.extend_from_slice(&lzma_body);

    Ok(encode_base32hex(&output, false))
}

/// Unwraps a Base32Hex BySquare QR string, verifies its `bysquare_type`,
/// version, LZMA payload, and raw-byte CRC32 checksum, and returns the
/// decoded header together with the tab-separated payload.
pub(crate) fn decode_envelope(
    qr: &str,
    expected_type: u8,
    expected_label: &str,
) -> Result<(Header, String)> {
    let bytes = decode_base32hex(qr, true)?;

    if bytes.len() < 4 {
        let mut ext = BTreeMap::new();
        ext.insert(
            "error".to_owned(),
            ExtensionValue::String(
                "Input is shorter than the header and payload length".to_owned(),
            ),
        );

        return Err(DecodeError::with_extensions(
            decode_error_message::LZMA_DECOMPRESSION_FAILED,
            ext,
        )
        .into());
    }

    let header_data = decode_header(&bytes);

    if header_data.bysquare_type != expected_type {
        let mut ext = BTreeMap::new();
        ext.insert(
            "bysquareType".to_owned(),
            ExtensionValue::Uint(u64::from(header_data.bysquare_type)),
        );

        return Err(DecodeError::with_extensions(
            format!(
                "Expected bysquareType {expected_type} ({expected_label}), got {}",
                header_data.bysquare_type
            ),
            ext,
        )
        .into());
    }

    if header_data.version > Version::V1_2_0.0 {
        let mut ext = BTreeMap::new();
        ext.insert(
            "version".to_owned(),
            ExtensionValue::Uint(u64::from(header_data.version)),
        );

        return Err(
            DecodeError::with_extensions(decode_error_message::UNSUPPORTED_VERSION, ext).into(),
        );
    }

    let payload_length = u16::from_le_bytes([bytes[2], bytes[3]]) as usize;

    let decompressed = lzma::decompress(&bytes[4..], payload_length).map_err(|err| {
        let mut ext = BTreeMap::new();
        ext.insert("error".to_owned(), ExtensionValue::String(err.to_string()));

        DecodeError::with_extensions(decode_error_message::LZMA_DECOMPRESSION_FAILED, ext)
    })?;

    if decompressed.len() < 4 {
        let mut ext = BTreeMap::new();
        ext.insert(
            "error".to_owned(),
            ExtensionValue::String(
                "Decompressed payload is shorter than the CRC32 checksum".to_owned(),
            ),
        );

        return Err(DecodeError::with_extensions(
            decode_error_message::LZMA_DECOMPRESSION_FAILED,
            ext,
        )
        .into());
    }

    let stored_checksum = u32::from_le_bytes([
        decompressed[0],
        decompressed[1],
        decompressed[2],
        decompressed[3],
    ]);
    let raw_body = &decompressed[4..];
    let computed_checksum = crc32fast::hash(raw_body);

    if stored_checksum != computed_checksum {
        let mut ext = BTreeMap::new();
        ext.insert(
            "stored".to_owned(),
            ExtensionValue::Uint(u64::from(stored_checksum)),
        );
        ext.insert(
            "computed".to_owned(),
            ExtensionValue::Uint(u64::from(computed_checksum)),
        );

        return Err(DecodeError::with_extensions("CRC32 checksum mismatch", ext).into());
    }

    let decoded = String::from_utf8_lossy(raw_body).into_owned();

    Ok((header_data, decoded))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_envelope_rejects_crc32_mismatch() {
        let mut checked = add_checksum("test-001\t0");
        checked[0] ^= 0xFF;
        let lzma_body = lzma::compress(&checked).unwrap();
        let header = build_bysquare_header(0x00, Version::V1_2_0.0, 0x00, 0x00).unwrap();
        let length = build_payload_length(checked.len()).unwrap();
        let mut raw = Vec::new();
        raw.extend_from_slice(&header);
        raw.extend_from_slice(&length);
        raw.extend_from_slice(&lzma_body);
        let qr = encode_base32hex(&raw, false);

        let err = decode_envelope(&qr, 0x00, "PAY").unwrap_err();

        let crate::Error::Decode(DecodeError {
            message,
            extensions,
        }) = err
        else {
            panic!("expected DecodeError, got {err:?}");
        };
        assert_eq!(message, "CRC32 checksum mismatch");
        assert!(extensions.contains_key("stored"));
        assert!(extensions.contains_key("computed"));
        assert_ne!(extensions.get("stored"), extensions.get("computed"));
    }
}
