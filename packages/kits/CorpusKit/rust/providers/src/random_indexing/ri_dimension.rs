/// Dimensionality of every index vector and context vector.
/// 2048 gives a good accuracy/memory trade-off for a resident estate
/// (2048 × 4 bytes = 8 KB per term in the vocab table). D=2^11 so
/// `% RI_DIMENSION` is exact: equivalent to masking the low 11 bits.
pub const RI_DIMENSION: usize = 2048;
