use crate::fingerprint256::Fingerprint256;
use crate::hyperplane::HyperplaneFamily;

use super::fingerprint;

/// Batched fingerprint computation for N rows. Returns
/// fingerprints in the same order as inputs. Panics if the four input
/// slices do not all have length N.
///
/// The implementation is a straightforward loop over `fingerprint`.
/// Any vectorized batch path must produce output bit-identical to
/// this loop for every input.
pub fn fingerprint_batch(
    bitmap_inputs: &[Vec<u64>],
    lattice_inputs: &[Vec<u64>],
    lineage_temporal_inputs: &[Vec<u64>],
    channel_source_inputs: &[Vec<u64>],
    families: &[HyperplaneFamily; 4],
) -> Vec<Fingerprint256> {
    let n = bitmap_inputs.len();
    assert_eq!(lattice_inputs.len(), n);
    assert_eq!(lineage_temporal_inputs.len(), n);
    assert_eq!(channel_source_inputs.len(), n);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        out.push(fingerprint(
            &bitmap_inputs[i],
            &lattice_inputs[i],
            &lineage_temporal_inputs[i],
            &channel_source_inputs[i],
            families,
        ));
    }
    out
}
