//! Tests for core shared primitives: base32hex, CRC32, header, deburr, classifier.

use bysquare::{
    EncodeError, Error, ExtensionValue, Header, MAX_COMPRESSED_SIZE, Version, add_checksum,
    build_bysquare_header, build_payload_length, crc32, deburr, decode_base32hex, decode_header,
    decode_options, encode_base32hex, encode_error_message, encode_options,
};

#[test]
fn base32hex_encode_with_padding() {
    let cases: &[(&[u8], &str)] = &[
        (&[], ""),
        (&[102], "CO======"),
        (&[102, 111], "CPNG===="),
        (&[102, 111, 111], "CPNMU==="),
        (&[102, 111, 111, 98], "CPNMUOG="),
        (&[102, 111, 111, 98, 97], "CPNMUOJ1"),
        (&[102, 111, 111, 98, 97, 114], "CPNMUOJ1E8======"),
    ];

    for (input, expected) in cases {
        let encoded = encode_base32hex(input, true);

        assert_eq!(encoded, *expected);
    }
}

#[test]
fn base32hex_encode_without_padding() {
    let single = encode_base32hex(&[102], false);
    let pair = encode_base32hex(&[102, 111], false);
    let triple = encode_base32hex(&[102, 111, 111], false);

    assert_eq!(single, "CO");
    assert_eq!(pair, "CPNG");
    assert_eq!(triple, "CPNMU");
}

#[test]
fn base32hex_decode_strict_and_loose() {
    assert_eq!(decode_base32hex("", false).unwrap(), Vec::<u8>::new());
    assert_eq!(decode_base32hex("CO======", false).unwrap(), vec![102]);
    assert_eq!(
        decode_base32hex("CPNMUOJ1E8======", false).unwrap(),
        vec![102, 111, 111, 98, 97, 114]
    );

    assert_eq!(decode_base32hex("CO", true).unwrap(), vec![102]);
    assert_eq!(decode_base32hex("cpng", true).unwrap(), vec![102, 111]);
    assert_eq!(decode_base32hex("CpNg", true).unwrap(), vec![102, 111]);

    for invalid in ["ABC@", "AB$C", "00\n00", "00\r00", "0000000\n"] {
        assert_eq!(
            decode_base32hex(invalid, false),
            Err(Error::InvalidBase32Hex)
        );
        assert_eq!(
            decode_base32hex(invalid, true),
            Err(Error::InvalidBase32Hex)
        );
    }
}

#[test]
fn header_build_and_decode() {
    let zeros = build_bysquare_header(0, 0, 0, 0).unwrap();
    let nibbles = build_bysquare_header(0b0001, 0b0010, 0b0011, 0b0100).unwrap();

    assert_eq!(zeros, [0x00, 0x00]);
    assert_eq!(nibbles, [0b0001_0010, 0b0011_0100]);

    let invalid_cases = [
        (
            [0xFF, Version::V1_0_0.0, 0, 0],
            encode_error_message::BY_SQUARE_TYPE,
        ),
        ([0, 0xFF, 0, 0], encode_error_message::VERSION),
        ([0, 0, 0xFF, 0], encode_error_message::DOCUMENT_TYPE),
        ([0, 0, 0, 0xFF], encode_error_message::RESERVED),
    ];

    for (input, expected_msg) in invalid_cases {
        let err = build_bysquare_header(input[0], input[1], input[2], input[3]).unwrap_err();

        let Error::Encode(EncodeError {
            message,
            extensions,
        }) = err
        else {
            panic!("expected EncodeError, got {err:?}");
        };
        assert_eq!(message, expected_msg);
        assert_eq!(
            extensions.get("invalidValue"),
            Some(&ExtensionValue::Uint(0xFF))
        );
    }

    let short = decode_header(&[0x12]);

    assert_eq!(
        short,
        Header {
            bysquare_type: 1,
            version: 2,
            document_type: 0,
            reserved: 0,
        }
    );

    for v in 0_u8..16 {
        let built = build_bysquare_header(v, 15 - v, v, 15 - v).unwrap();

        let decoded = decode_header(&built);

        assert_eq!(
            decoded,
            Header {
                bysquare_type: v,
                version: 15 - v,
                document_type: v,
                reserved: 15 - v,
            }
        );
    }
}

#[test]
fn payload_length_and_checksum() {
    let zero = build_payload_length(0).unwrap();
    let sample = build_payload_length(0x1234).unwrap();
    let max_valid = build_payload_length(65_535).unwrap();

    assert_eq!(zero, [0x00, 0x00]);
    assert_eq!(sample, [0x34, 0x12]);
    assert_eq!(max_valid, [0xFF, 0xFF]);

    let err = build_payload_length(MAX_COMPRESSED_SIZE).unwrap_err();

    let Error::Encode(EncodeError { message, .. }) = err else {
        panic!("expected EncodeError, got {err:?}");
    };
    assert_eq!(message, encode_error_message::HEADER_DATA_SIZE);

    let payload = "Ján Nováček ľščťžýáíé";

    let checked = add_checksum(payload);

    assert_eq!(checked.len(), 4 + payload.len());
    assert_eq!(
        u32::from_le_bytes([checked[0], checked[1], checked[2], checked[3]]),
        crc32(payload)
    );
    assert_eq!(&checked[4..], payload.as_bytes());
}

#[test]
fn deburr_matches_ts_and_go() {
    assert_eq!(deburr("ľščťžýáíéúäôňďŕĺ"), "lsctzyaieuaondrl");
    assert_eq!(deburr("ĽŠČŤŽÝÁÍÉÚÄÔŇĎŔĹ"), "LSCTZYAIEUAONDRL");
    assert_eq!(deburr("Příliš žluťoučký kůň"), "Prilis zlutoucky kun");
    assert_eq!(deburr("Straße"), "Strasse");
    assert_eq!(deburr("Łódź"), "Lodz");
    assert_eq!(deburr("e\u{0301}a\u{0308}"), "ea");
    assert_eq!(deburr(""), "");
}

#[test]
fn classifier_encode_and_decode_options() {
    let encoded = encode_options(&[1, 64, 512]);
    let decoded = decode_options(encoded);
    let empty = decode_options(0);

    assert_eq!(encoded, 577);
    assert_eq!(decoded, vec![512, 64, 1]);
    assert_eq!(empty, Vec::<u16>::new());
}
