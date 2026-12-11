//! CLI for encoding and decoding Slovak PAY by square and Invoice by square QR payloads.

use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::ExitCode;

use bysquare::{Version, decode_base32hex, decode_header, invoice, pay};

const VERSION: &str = env!("CARGO_PKG_VERSION");

const USAGE: &str = "\
bysquare - Slovak BySquare QR standard

USAGE:
    bysquare pay encode [OPTIONS] <input.json>
    bysquare pay decode <qr-string>
    bysquare invoice encode [OPTIONS] <input.json>
    bysquare invoice decode <qr-string>
    bysquare decode <qr-string>
    bysquare version

COMMANDS:
    pay          PAY by square operations
    invoice      Invoice by square operations
    decode       Auto-detect and decode any BySquare QR string
    version      Print version information

PAY ENCODE OPTIONS:
    -D, --no-deburr           Keep diacritics (deburr enabled by default)
    -V, --no-validate         Skip validation (validation enabled by default)
    -s, --spec-version VER    Specification version: 1.0.0, 1.1.0, 1.2.0 (default: 1.2.0)

INVOICE ENCODE OPTIONS:
    -V, --no-validate         Skip validation (validation enabled by default)
    -s, --spec-version VER    Specification version: 1.0.0 (default: 1.0.0)

EXAMPLES:
    # PAY: Encode with defaults
    $ bysquare pay encode payment.json

    # PAY: Encode from stdin
    $ echo '{\"payments\":[...]}' | bysquare pay encode -

    # PAY: Decode QR string
    $ bysquare pay decode \"00D80...\"

    # Invoice: Encode
    $ bysquare invoice encode invoice.json

    # Auto-detect and decode any BySquare QR
    $ bysquare decode \"00D80...\"

For more information, visit: https://github.com/xseman/bysquare
";

struct EncodeFlags<'a> {
    no_deburr: bool,
    no_validate: bool,
    spec_version: &'a str,
    positionals: Vec<&'a str>,
    help: bool,
}

fn parse_encode_flags<'a>(
    args: &'a [String],
    default_version: &'a str,
    allow_no_deburr: bool,
) -> Result<EncodeFlags<'a>, String> {
    let mut flags = EncodeFlags {
        no_deburr: false,
        no_validate: false,
        spec_version: default_version,
        positionals: Vec::new(),
        help: false,
    };

    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "-h" | "--help" => {
                flags.help = true;
                return Ok(flags);
            }
            "-D" | "--no-deburr" if allow_no_deburr => flags.no_deburr = true,
            "-V" | "--no-validate" => flags.no_validate = true,
            "-s" | "--spec-version" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    return Err(format!("flag needs an argument: {arg}"));
                };
                flags.spec_version = val.as_str();
            }
            _ if arg.starts_with("--spec-version=") => {
                flags.spec_version = arg.trim_start_matches("--spec-version=");
            }
            _ if arg.starts_with("-s=") => {
                flags.spec_version = arg.trim_start_matches("-s=");
            }
            "--" => {
                flags
                    .positionals
                    .extend(args[i + 1..].iter().map(String::as_str));
                break;
            }
            _ if arg.starts_with('-') && arg != "-" => {
                return Err(format!("unknown flag: {arg}"));
            }
            _ => flags.positionals.push(arg),
        }
        i += 1;
    }

    Ok(flags)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut stdin = io::stdin().lock();
    let mut stdout = io::stdout().lock();
    let mut stderr = io::stderr().lock();

    let code = run(&args, &mut stdin, &mut stdout, &mut stderr);
    ExitCode::from(code)
}

fn run<R: Read, W1: Write, W2: Write>(
    args: &[String],
    input: &mut R,
    out: &mut W1,
    err_out: &mut W2,
) -> u8 {
    if args.is_empty() {
        let _ = write!(err_out, "{USAGE}");
        return 1;
    }

    let result = match args[0].as_str() {
        "pay" => cmd_pay(&args[1..], input, out),
        "invoice" => cmd_invoice(&args[1..], input, out),
        "decode" => cmd_decode_auto(&args[1..], input, out),
        "version" | "-v" | "--version" => {
            let _ = writeln!(out, "bysquare version {VERSION}");
            Ok(())
        }
        "help" | "-h" | "--help" => {
            let _ = write!(out, "{USAGE}");
            Ok(())
        }
        other => {
            let _ = write!(err_out, "Unknown command: {other}\n\n{USAGE}");
            return 1;
        }
    };

    if let Err(err) = result {
        let _ = writeln!(err_out, "Error: {err}");
        return 1;
    }

    0
}

fn cmd_pay<R: Read, W: Write>(args: &[String], input: &mut R, out: &mut W) -> Result<(), String> {
    let Some((subcommand, rest)) = args.split_first() else {
        return Err("missing subcommand: encode or decode".to_owned());
    };

    match subcommand.as_str() {
        "encode" => cmd_pay_encode(rest, input, out),
        "decode" => cmd_pay_decode(rest, input, out),
        "-h" | "--help" | "help" => {
            write!(out, "{USAGE}").map_err(|err| format!("failed to write output: {err}"))
        }
        other => Err(format!("unknown pay subcommand: {other}")),
    }
}

fn cmd_pay_encode<R: Read, W: Write>(
    args: &[String],
    input: &mut R,
    out: &mut W,
) -> Result<(), String> {
    let flags = parse_encode_flags(args, "1.2.0", true)?;
    if flags.help {
        return write!(out, "{USAGE}").map_err(|err| format!("failed to write output: {err}"));
    }

    if flags.positionals.is_empty() {
        return Err("missing input file argument".to_owned());
    }

    let version = parse_version(flags.spec_version)?;
    let options = pay::EncodeOptions {
        deburr: !flags.no_deburr,
        validate: !flags.no_validate,
        version,
    };

    for input_file in flags.positionals {
        process_pay_file(input_file, options, input, out)?;
    }

    Ok(())
}

fn encode_pay_and_print<W: Write>(
    data: &[u8],
    options: pay::EncodeOptions,
    out: &mut W,
) -> Result<(), String> {
    let model: pay::DataModel =
        serde_json::from_slice(data).map_err(|err| format!("failed to parse JSON: {err}"))?;

    let qr = pay::encode_with_options(&model, options)
        .map_err(|err| format!("encoding failed: {err}"))?;

    writeln!(out, "{qr}").map_err(|err| format!("failed to write output: {err}"))
}

fn process_pay_file<R: Read, W: Write>(
    input_file: &str,
    options: pay::EncodeOptions,
    input: &mut R,
    out: &mut W,
) -> Result<(), String> {
    let bytes = read_input(input_file, input)?;

    if Path::new(input_file)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("jsonl"))
    {
        let text =
            String::from_utf8(bytes).map_err(|err| format!("failed to parse JSON: {err}"))?;

        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }

            encode_pay_and_print(trimmed.as_bytes(), options, out)?;
        }

        return Ok(());
    }

    encode_pay_and_print(&bytes, options, out)
}

fn cmd_pay_decode<R: Read, W: Write>(
    args: &[String],
    input: &mut R,
    out: &mut W,
) -> Result<(), String> {
    let qr = read_qr_input(args, input)?;
    let model = pay::decode(&qr).map_err(|err| format!("decoding failed: {err}"))?;

    print_json(&model, out)
}

fn cmd_invoice<R: Read, W: Write>(
    args: &[String],
    input: &mut R,
    out: &mut W,
) -> Result<(), String> {
    let Some((subcommand, rest)) = args.split_first() else {
        return Err("missing subcommand: encode or decode".to_owned());
    };

    match subcommand.as_str() {
        "encode" => cmd_invoice_encode(rest, input, out),
        "decode" => cmd_invoice_decode(rest, input, out),
        "-h" | "--help" | "help" => {
            write!(out, "{USAGE}").map_err(|err| format!("failed to write output: {err}"))
        }
        other => Err(format!("unknown invoice subcommand: {other}")),
    }
}

fn cmd_invoice_encode<R: Read, W: Write>(
    args: &[String],
    input: &mut R,
    out: &mut W,
) -> Result<(), String> {
    let flags = parse_encode_flags(args, "1.0.0", false)?;
    if flags.help {
        return write!(out, "{USAGE}").map_err(|err| format!("failed to write output: {err}"));
    }

    if flags.positionals.is_empty() {
        return Err("missing input file argument".to_owned());
    }

    let version = parse_version(flags.spec_version)?;
    let options = invoice::EncodeOptions {
        validate: !flags.no_validate,
        version,
    };

    for input_file in flags.positionals {
        let bytes = read_input(input_file, input)?;
        let model: invoice::DataModel =
            serde_json::from_slice(&bytes).map_err(|err| format!("failed to parse JSON: {err}"))?;
        let qr = invoice::encode_with_options(&model, options)
            .map_err(|err| format!("encoding failed: {err}"))?;

        writeln!(out, "{qr}").map_err(|err| format!("failed to write output: {err}"))?;
    }

    Ok(())
}

fn cmd_invoice_decode<R: Read, W: Write>(
    args: &[String],
    input: &mut R,
    out: &mut W,
) -> Result<(), String> {
    let qr = read_qr_input(args, input)?;
    let model = invoice::decode(&qr).map_err(|err| format!("decoding failed: {err}"))?;

    print_json(&model, out)
}

fn cmd_decode_auto<R: Read, W: Write>(
    args: &[String],
    input: &mut R,
    out: &mut W,
) -> Result<(), String> {
    let qr = read_qr_input(args, input)?;
    let raw_bytes = decode_base32hex(&qr, true)
        .map_err(|err| format!("decoding failed: invalid base32hex: {err}"))?;

    if raw_bytes.len() < 2 {
        return Err("input too short".to_owned());
    }

    let header = decode_header(&raw_bytes);

    match header.bysquare_type {
        0x00 => {
            let model = pay::decode(&qr).map_err(|err| format!("decoding failed: {err}"))?;
            print_json(&model, out)
        }
        0x01 => {
            let model = invoice::decode(&qr).map_err(|err| format!("decoding failed: {err}"))?;
            print_json(&model, out)
        }
        other => Err(format!("unsupported bysquareType: {other}")),
    }
}

fn read_input<R: Read>(path: &str, input: &mut R) -> Result<Vec<u8>, String> {
    if path == "-" {
        let mut buf = Vec::new();
        input
            .read_to_end(&mut buf)
            .map_err(|err| format!("failed to read stdin: {err}"))?;

        return Ok(buf);
    }

    fs::read(path).map_err(|err| format!("failed to read input: {err}"))
}

fn read_qr_input<R: Read>(args: &[String], input: &mut R) -> Result<String, String> {
    let Some(qr_input) = args.first() else {
        return Err("missing QR string argument".to_owned());
    };

    if qr_input == "-" {
        let mut buf = String::new();
        input
            .read_to_string(&mut buf)
            .map_err(|err| format!("failed to read stdin: {err}"))?;

        return Ok(buf.trim().to_owned());
    }

    let path = Path::new(qr_input);
    if path.is_file() {
        let content =
            fs::read_to_string(path).map_err(|err| format!("failed to read file: {err}"))?;

        return Ok(content.trim().to_owned());
    }

    Ok(qr_input.clone())
}

fn parse_version(s: &str) -> Result<Version, String> {
    match s {
        "1.0.0" => Ok(Version::V1_0_0),
        "1.1.0" => Ok(Version::V1_1_0),
        "1.2.0" => Ok(Version::V1_2_0),
        other => Err(format!(
            "unsupported spec version: {other} (use 1.0.0, 1.1.0, or 1.2.0)"
        )),
    }
}

fn print_json<T: serde::Serialize, W: Write>(value: &T, out: &mut W) -> Result<(), String> {
    let formatted = serde_json::to_string_pretty(value)
        .map_err(|err| format!("failed to marshal JSON: {err}"))?;

    writeln!(out, "{formatted}").map_err(|err| format!("failed to write output: {err}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn invoke(args: &[&str], stdin_data: &str) -> (u8, String, String) {
        let args: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
        let mut input = stdin_data.as_bytes();
        let mut out = Vec::new();
        let mut err = Vec::new();

        let code = run(&args, &mut input, &mut out, &mut err);

        (
            code,
            String::from_utf8(out).expect("utf8 stdout"),
            String::from_utf8(err).expect("utf8 stderr"),
        )
    }

    const SAMPLE_PAY_JSON: &str = r#"{
        "invoiceId": "random-id",
        "payments": [{
            "type": 1,
            "amount": 100.0,
            "currencyCode": "EUR",
            "variableSymbol": "123",
            "bankAccounts": [{"iban": "SK9611000000002918599669"}],
            "beneficiary": {"name": "John Doe"}
        }]
    }"#;

    #[test]
    fn no_args_prints_usage_and_exits_nonzero() {
        let (code, _, stderr) = invoke(&[], "");

        assert_eq!(code, 1);
        assert!(stderr.contains("USAGE:"));
    }

    #[test]
    fn version_and_help_commands() {
        let (code, stdout, _) = invoke(&["version"], "");

        assert_eq!(code, 0);
        assert_eq!(stdout.trim(), format!("bysquare version {VERSION}"));

        let (code, stdout, _) = invoke(&["--help"], "");

        assert_eq!(code, 0);
        assert!(stdout.contains("USAGE:"));

        let (code, stdout, _) = invoke(&["pay", "encode", "--help"], "");

        assert_eq!(code, 0);
        assert!(stdout.contains("USAGE:"));
    }

    #[test]
    fn unknown_command_exits_nonzero() {
        let (code, _, stderr) = invoke(&["bogus"], "");

        assert_eq!(code, 1);
        assert!(stderr.contains("Unknown command: bogus"));
    }

    #[test]
    fn pay_encode_flags_via_stdin() {
        let diacritics_json = r#"{
            "payments": [{
                "type": 1,
                "amount": 10,
                "currencyCode": "EUR",
                "paymentNote": "Faktúra č. 1",
                "bankAccounts": [{"iban": "SK9611000000002918599669"}],
                "beneficiary": {"name": "Ján Novák"}
            }]
        }"#;

        let (code, encoded, _) = invoke(&["pay", "encode", "--no-deburr", "-"], diacritics_json);

        assert_eq!(code, 0);
        let decoded = pay::decode(encoded.trim()).expect("decode");
        assert_eq!(decoded.payments[0].beneficiary.name, "Ján Novák");

        let (code, encoded, _) = invoke(
            &["pay", "encode", "--spec-version=1.0.0", "-"],
            SAMPLE_PAY_JSON,
        );

        assert_eq!(code, 0);
        let raw = decode_base32hex(encoded.trim(), true).expect("base32hex");
        assert_eq!(decode_header(&raw).version, Version::V1_0_0.0);

        let (code, _, stderr) = invoke(
            &["pay", "encode", "--spec-version", "9.9.9", "-"],
            SAMPLE_PAY_JSON,
        );

        assert_eq!(code, 1);
        assert!(stderr.contains("unsupported spec version"));
    }

    #[test]
    fn subcommand_errors() {
        let (code, _, stderr) = invoke(&["pay"], "");

        assert_eq!(code, 1);
        assert!(stderr.contains("missing subcommand"));

        let (code, _, stderr) = invoke(&["invoice", "unknown"], "");

        assert_eq!(code, 1);
        assert!(stderr.contains("unknown invoice subcommand"));

        let (code, _, stderr) = invoke(&["invoice", "encode", "--no-deburr", "-"], "{}");

        assert_eq!(code, 1);
        assert!(stderr.contains("unknown flag"));
    }
}
