#[cfg(feature = "serde-support")]
use super::hyperplane_family_raw::HyperplaneFamilyRaw;
use super::Hyperplane;

/// A family of 64 hyperplanes covering one fingerprint block.
/// The family is an in-memory value and is not stored in the estate
/// manifest. For an estate, LocusKit builds it from the UUID-derived
/// base seed through `block_families` (LOCUSKIT_SPEC B-7c).
#[cfg_attr(feature = "serde-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde-support", serde(try_from = "HyperplaneFamilyRaw"))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HyperplaneFamily {
    /// Fingerprint block this family serves: 0, 1, 2, or 3.
    #[cfg_attr(feature = "serde-support", serde(rename = "blockIndex"))]
    pub block_index: usize,        // 0, 1, 2, or 3
    /// Input width in bits: 192 for block 0, 64 for blocks 1..3.
    #[cfg_attr(feature = "serde-support", serde(rename = "inputBitLength"))]
    pub input_bit_length: usize,   // 192 for block 0, 64 for blocks 1..3
    /// Exactly 64 planes, one per output bit.
    pub planes: Vec<Hyperplane>,   // exactly 64 planes (name matches Swift)
}
