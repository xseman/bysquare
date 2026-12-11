//! CRC32 checksum calculation.

/// Returns the IEEE CRC32 checksum of the string's UTF-8 bytes.
pub fn crc32(data: &str) -> u32 {
    crc32fast::hash(data.as_bytes())
}
