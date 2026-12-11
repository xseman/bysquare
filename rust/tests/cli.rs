//! End-to-end tests for the `bysquare` CLI binary.

use std::path::PathBuf;
use std::process::Command;

use bysquare::{invoice, pay};

fn cli_bin() -> &'static str {
    env!("CARGO_BIN_EXE_bysquare")
}

fn example_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../examples/cli")
        .join(name)
}

#[test]
fn cli_encodes_and_decodes_example_json() {
    let encode = Command::new(cli_bin())
        .args(["pay", "encode"])
        .arg(example_path("example.json"))
        .output()
        .expect("run pay encode");

    assert!(
        encode.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&encode.stderr)
    );

    let qr = String::from_utf8(encode.stdout).unwrap();
    let qr = qr.trim();

    let decode = Command::new(cli_bin())
        .args(["decode", qr])
        .output()
        .expect("run auto decode");

    assert!(
        decode.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&decode.stderr)
    );

    let decoded: pay::DataModel = serde_json::from_slice(&decode.stdout).unwrap();

    assert_eq!(decoded.invoice_id, "random-id");
    assert_eq!(decoded.payments.len(), 1);
    assert_eq!(decoded.payments[0].amount, 100.0);
}

#[test]
fn cli_encodes_jsonl_file() {
    let encode = Command::new(cli_bin())
        .args(["pay", "encode"])
        .arg(example_path("example.jsonl"))
        .output()
        .expect("run pay encode jsonl");

    assert!(
        encode.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&encode.stderr)
    );

    let stdout = String::from_utf8(encode.stdout).unwrap();
    let lines: Vec<&str> = stdout.lines().filter(|l| !l.trim().is_empty()).collect();

    assert!(
        lines.len() >= 2,
        "expected multiple QR lines, got {lines:?}"
    );

    for line in lines {
        pay::decode(line).expect("each JSONL QR must decode");
    }
}

#[test]
fn cli_encodes_and_decodes_invoice_json() {
    let encode = Command::new(cli_bin())
        .args(["invoice", "encode"])
        .arg(example_path("invoice.json"))
        .output()
        .expect("run invoice encode");

    assert!(
        encode.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&encode.stderr)
    );

    let qr = String::from_utf8(encode.stdout).unwrap();
    let qr = qr.trim();

    let decode = Command::new(cli_bin())
        .args(["invoice", "decode", qr])
        .output()
        .expect("run invoice decode");

    assert!(
        decode.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&decode.stderr)
    );

    let decoded: invoice::DataModel = serde_json::from_slice(&decode.stdout).unwrap();

    assert_eq!(decoded.invoice_id, "FV2024001");
    assert_eq!(decoded.supplier_party.party.party_name, "Supplier s.r.o.");
}

#[test]
fn cli_error_paths_exit_nonzero() {
    let missing_file = Command::new(cli_bin())
        .args(["pay", "encode", "does-not-exist.json"])
        .output()
        .expect("run missing file");

    assert!(!missing_file.status.success());
    assert!(String::from_utf8_lossy(&missing_file.stderr).contains("failed to read input"));

    let invalid_qr = Command::new(cli_bin())
        .args(["decode", "!!!INVALID!!!"])
        .output()
        .expect("run invalid qr");

    assert!(!invalid_qr.status.success());
    assert!(String::from_utf8_lossy(&invalid_qr.stderr).contains("invalid base32hex"));

    let bad_version = Command::new(cli_bin())
        .args(["pay", "encode", "--spec-version", "9.9.9"])
        .arg(example_path("example.json"))
        .output()
        .expect("run bad version");

    assert!(!bad_version.status.success());
    assert!(String::from_utf8_lossy(&bad_version.stderr).contains("unsupported spec version"));
}
