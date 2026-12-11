//! Headerless LZMA1 framing matching the BySquare specification
//! (`lc=3, lp=0, pb=2`, dictionary size `2^17`).

use std::io::{Read, Write};

use lzma_rust2::{LzmaOptions, LzmaReader, LzmaWriter};

/// Fixed LZMA properties byte: `(pb * 5 + lp) * 9 + lc = (2 * 5 + 0) * 9 + 3 = 0x5D`.
const PROPERTIES_BYTE: u8 = 0x5D;

/// Dictionary size required by the BySquare specification (`2^17 = 131072`).
const DICT_SIZE: u32 = 131_072;

/// Compresses `data` as a raw LZMA1 stream (`lc=3, lp=0, pb=2`, 128 KiB
/// dictionary) without the 13-byte `.lzma` header.
///
/// `@see 3.11.`
pub fn compress(data: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut options = LzmaOptions::with_preset(6);
    options.lc = 3;
    options.lp = 0;
    options.pb = 2;
    options.dict_size = DICT_SIZE;

    let mut writer = LzmaWriter::new(Vec::new(), &options, false, false, Some(data.len() as u64))?;
    writer.write_all(data)?;

    writer.finish()
}

/// Decompresses a headerless LZMA1 body of `uncompressed_size` bytes using
/// the fixed BySquare properties (`0x5D`, 128 KiB dictionary).
///
/// `@see 3.11.`
pub fn decompress(compressed: &[u8], uncompressed_size: usize) -> std::io::Result<Vec<u8>> {
    let mut reader = LzmaReader::new_with_props(
        compressed,
        uncompressed_size as u64,
        PROPERTIES_BYTE,
        DICT_SIZE,
        None,
    )?;

    let mut out = Vec::with_capacity(uncompressed_size);
    reader.read_to_end(&mut out)?;

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_payloads() {
        let large = vec![b'x'; 5_000];
        let cases: &[&[u8]] = &[b"", b"a", b"random-id\t1\t1\t100\tEUR", &large];

        for payload in cases {
            let compressed = compress(payload).expect("compress");
            let decompressed = decompress(&compressed, payload.len()).expect("decompress");
            assert_eq!(decompressed, *payload);
        }
    }

    #[test]
    fn decompress_garbage_errors() {
        assert!(decompress(&[0xFF, 0xFF, 0xFF, 0xFF], 10).is_err());
    }
}
