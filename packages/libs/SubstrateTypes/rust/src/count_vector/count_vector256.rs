/// Count-vector `(c, n)` over the 256-bit fingerprint space.
///
/// `counts[j]` is the number of accumulated members whose bit j is
/// set; `n` is the member count. The all-zero value is the fold
/// identity. Counts are `u32`; `accumulate` and `merge` use
/// `wrapping_add`, so a count wraps rather than panics on overflow.
/// In practice 4.3 billion members per vector exceeds any realistic
/// node subtree size, so wrap is not expected.
#[cfg_attr(feature = "serde-support", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountVector256 {
    // Serde's built-in [T; N] impls only cover N ≤ 32, so the 256-wide
    // field uses serde_big_array::BigArray. The JSON form is a plain
    // array of 256 numbers.
    #[cfg_attr(feature = "serde-support", serde(with = "serde_big_array::BigArray"))]
    pub(super) counts: [u32; 256],
    pub(super) n: u32,
}
