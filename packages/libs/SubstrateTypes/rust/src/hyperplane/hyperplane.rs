#[cfg(feature = "serde-support")]
use super::hyperplane_raw::HyperplaneRaw;

/// A single ±1-valued hyperplane of arbitrary bit-length, encoded
/// as two bitmasks. `positive_mask` has a 1 wherever the
/// hyperplane has +1; `negative_mask` has a 1 wherever the
/// hyperplane has −1; both have 0 elsewhere.
#[cfg_attr(feature = "serde-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde-support", serde(try_from = "HyperplaneRaw"))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hyperplane {
    /// Bit `i` is set where the plane has +1.
    #[cfg_attr(feature = "serde-support", serde(rename = "positiveMask"))]
    pub positive_mask: Vec<u64>,
    /// Bit `i` is set where the plane has -1.
    #[cfg_attr(feature = "serde-support", serde(rename = "negativeMask"))]
    pub negative_mask: Vec<u64>,
    /// Number of input bits the plane covers.
    #[cfg_attr(feature = "serde-support", serde(rename = "bitLength"))]
    pub bit_length: usize,
}
