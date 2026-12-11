//! Error types returned by BySquare encoding, decoding, and validation.

use std::collections::BTreeMap;
use std::fmt;

/// Standard messages carried by [`EncodeError`].
pub mod encode_error_message {
    /// Header `bysquareType` nibble outside `<0, 15>`.
    pub const BY_SQUARE_TYPE: &str = "Invalid BySquareType value in header, valid range <0,15>";
    /// Header `version` nibble outside `<0, 15>`.
    pub const VERSION: &str = "Invalid Version value in header";
    /// Header `documentType` nibble outside `<0, 15>`.
    pub const DOCUMENT_TYPE: &str = "Invalid DocumentType value in header, valid range <0,15>";
    /// Header `reserved` nibble outside `<0, 15>`.
    pub const RESERVED: &str = "Invalid Reserved value in header, valid range <0,15>";
    /// Uncompressed payload length at or above [`crate::MAX_COMPRESSED_SIZE`].
    pub const HEADER_DATA_SIZE: &str = "Allowed header data size exceeded";
}

/// Standard messages carried by [`DecodeError`].
pub mod decode_error_message {
    /// Required IBAN field was empty during deserialization.
    pub const MISSING_IBAN: &str = "IBAN is missing";
    /// LZMA decompression or framing check failed.
    pub const LZMA_DECOMPRESSION_FAILED: &str = "LZMA decompression failed";
    /// Header carries a version higher than [`crate::Version::V1_2_0`].
    pub const UNSUPPORTED_VERSION: &str = "Unsupported version";
}

/// Detail map value attached to [`EncodeError`] and [`DecodeError`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtensionValue {
    /// Unsigned integer detail (for example, nibble value, checksum, size).
    Uint(u64),
    /// Textual detail (for example, underlying cause message).
    String(String),
}

impl fmt::Display for ExtensionValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Uint(v) => write!(f, "{v}"),
            Self::String(s) => f.write_str(s),
        }
    }
}

/// Input that cannot be encoded: a header nibble out of range or a payload
/// past [`crate::MAX_COMPRESSED_SIZE`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodeError {
    /// Human-readable error message.
    pub message: String,
    /// Structured error details matching the TypeScript and Go implementations.
    pub extensions: BTreeMap<String, ExtensionValue>,
}

impl EncodeError {
    /// Creates an [`EncodeError`] with the given message and empty extensions.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            extensions: BTreeMap::new(),
        }
    }

    /// Creates an [`EncodeError`] with message and structured extensions.
    pub fn with_extensions(
        message: impl Into<String>,
        extensions: BTreeMap<String, ExtensionValue>,
    ) -> Self {
        Self {
            message: message.into(),
            extensions,
        }
    }
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for EncodeError {}

/// QR string that cannot be decoded: an unsupported version, failed
/// decompression, wrong document type, missing required field, or checksum
/// mismatch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodeError {
    /// Human-readable error message.
    pub message: String,
    /// Structured error details matching the TypeScript and Go implementations.
    pub extensions: BTreeMap<String, ExtensionValue>,
}

impl DecodeError {
    /// Creates a [`DecodeError`] with the given message and empty extensions.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            extensions: BTreeMap::new(),
        }
    }

    /// Creates a [`DecodeError`] with message and structured extensions.
    pub fn with_extensions(
        message: impl Into<String>,
        extensions: BTreeMap<String, ExtensionValue>,
    ) -> Self {
        Self {
            message: message.into(),
            extensions,
        }
    }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for DecodeError {}

/// A field in a data model failed validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    /// Human-readable explanation of what failed validation.
    pub message: String,
    /// Path to the failing field in the data model (for example,
    /// `"payments[0].bankAccounts[1].iban"`).
    pub path: String,
}

impl ValidationError {
    /// Creates a [`ValidationError`] for a field at `path`.
    pub fn new(message: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            path: path.into(),
        }
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (path: {})", self.message, self.path)
    }
}

impl std::error::Error for ValidationError {}

/// Top-level error type returned by BySquare operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Input is not valid base32hex.
    InvalidBase32Hex,
    /// Encoding failed.
    Encode(EncodeError),
    /// Decoding failed.
    Decode(DecodeError),
    /// Validation failed.
    Validation(ValidationError),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidBase32Hex => f.write_str("invalid base32hex string"),
            Self::Encode(err) => err.fmt(f),
            Self::Decode(err) => err.fmt(f),
            Self::Validation(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidBase32Hex => None,
            Self::Encode(err) => Some(err),
            Self::Decode(err) => Some(err),
            Self::Validation(err) => Some(err),
        }
    }
}

impl From<EncodeError> for Error {
    fn from(value: EncodeError) -> Self {
        Self::Encode(value)
    }
}

impl From<DecodeError> for Error {
    fn from(value: DecodeError) -> Self {
        Self::Decode(value)
    }
}

impl From<ValidationError> for Error {
    fn from(value: ValidationError) -> Self {
        Self::Validation(value)
    }
}

/// Convenience result alias for BySquare operations.
pub type Result<T> = std::result::Result<T, Error>;
