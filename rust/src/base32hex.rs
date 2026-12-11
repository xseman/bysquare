//! Base32Hex encoding and decoding using RFC 4648 extended hex alphabet.

use data_encoding::{BASE32HEX, BASE32HEX_NOPAD};

use crate::errors::{Error, Result};

/// Encodes bytes to a Base32Hex string using the RFC 4648 extended hex
/// alphabet (`0-9`, `A-V`).
pub fn encode_base32hex(input: &[u8], add_padding: bool) -> String {
    if add_padding {
        BASE32HEX.encode(input)
    } else {
        BASE32HEX_NOPAD.encode(input)
    }
}

/// Decodes a Base32Hex string to bytes using the RFC 4648 extended hex
/// alphabet (`0-9`, `A-V`).
///
/// When `loose` is `true`, input is upper-cased and padded to an 8-character
/// boundary when needed. Newlines (`\r`, `\n`) are always rejected.
pub fn decode_base32hex(input: &str, loose: bool) -> Result<Vec<u8>> {
    if input.is_empty() {
        return Ok(Vec::new());
    }

    if input.contains(['\r', '\n']) {
        return Err(Error::InvalidBase32Hex);
    }

    let normalized = if loose {
        let mut upper = input.to_ascii_uppercase();
        let padding_needed = (8 - (upper.len() % 8)) % 8;
        for _ in 0..padding_needed {
            upper.push('=');
        }

        upper
    } else {
        input.to_owned()
    };

    let decoded = if normalized.contains('=') {
        BASE32HEX.decode(normalized.as_bytes())
    } else {
        BASE32HEX_NOPAD.decode(normalized.as_bytes())
    };

    decoded.map_err(|_| Error::InvalidBase32Hex)
}
