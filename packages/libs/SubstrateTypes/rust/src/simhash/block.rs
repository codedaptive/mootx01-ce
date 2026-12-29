use crate::hyperplane::HyperplaneFamily;

/// Computes one 64-bit SimHash block over input vector `v` using
/// the given hyperplane family. The `family.block_index` is
/// informational; the caller is responsible for routing the
/// correct family to each block.
///
/// Reference algorithm (cookbook § 3.6):
///
/// ```text
///   for k in 0..64:
///       result_bit_k = 1 if sign(<v, family.planes[k]>) > 0 else 0
/// ```
#[inline]
pub fn block(v: &[u64], family: &HyperplaneFamily) -> u64 {
    let mut result: u64 = 0;
    for k in 0..64 {
        if family.planes[k].sign(v) {
            result |= 1u64 << k;
        }
    }
    result
}
