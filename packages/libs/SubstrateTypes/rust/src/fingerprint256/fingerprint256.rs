/// 256-bit row fingerprint, four 64-bit blocks.
///
/// `block0` carries Bitmap-LSH, `block1` Lattice-LSH, `block2`
/// Lineage+Temporal, `block3` Channel+Source. See cookbook § 3
/// for block-by-block construction rules.
#[cfg_attr(feature = "serde-support", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Fingerprint256 {
    /// Bitmap-LSH block (§ 3.2).
    pub block0: u64,
    /// Lattice-LSH block (§ 3.3).
    pub block1: u64,
    /// Lineage+Temporal block (§ 3.4).
    pub block2: u64,
    /// Channel+Source block (§ 3.5).
    pub block3: u64,
}
