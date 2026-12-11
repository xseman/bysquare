//! Classifier bit-flag encoding and decoding (for example, standing-order months).

/// Encodes multiple classifier options by summing their values.
///
/// `@see Appendix A, Table 10`
pub fn encode_options(options: &[u16]) -> u16 {
    options.iter().copied().fold(0_u16, u16::wrapping_add)
}

/// Decodes a summed classifier bitmask back into individual power-of-two
/// options in descending order.
///
/// `@see Appendix A, Table 10`
pub fn decode_options(encoded: u16) -> Vec<u16> {
    if encoded == 0 {
        return Vec::new();
    }

    let mut result = Vec::new();
    let mut remaining = encoded;
    let highest_bit = remaining.ilog2();

    for shift in (0..=highest_bit).rev() {
        let bit = 1_u16 << shift;
        if bit <= remaining {
            remaining -= bit;
            result.push(bit);
        }
    }

    result
}
