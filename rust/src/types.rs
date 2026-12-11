//! Shared types for the BySquare format.

use serde::{Deserialize, Serialize};

/// BySquare format version stored in the header's version nibble.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct Version(pub u8);

impl Version {
    /// Original PAY by square specification (released 2013-02-22).
    pub const V1_0_0: Self = Self(0x00);

    /// Added fields for beneficiary name and address (released 2015-06-24).
    pub const V1_1_0: Self = Self(0x01);

    /// Beneficiary name is required (released 2025-04-01).
    pub const V1_2_0: Self = Self(0x02);
}

impl From<u8> for Version {
    fn from(value: u8) -> Self {
        Self(value)
    }
}

impl From<Version> for u8 {
    fn from(value: Version) -> Self {
        value.0
    }
}
