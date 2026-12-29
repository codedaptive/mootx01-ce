use crate::fingerprint256::Fingerprint256;
use crate::hyperplane::HyperplaneFamily;

use super::block;

/// Computes a full 256-bit fingerprint from the four block input
/// vectors and the four hyperplane families (H_0..H_3) passed in.
/// For an estate, LocusKit builds them from the estate UUID
/// (LOCUSKIT_SPEC B-7c). The
/// caller assembles the input vectors per § 3.2..§ 3.5; this
/// function does the math.
pub fn fingerprint(
    bitmap_input: &[u64],
    lattice_input: &[u64],
    lineage_temporal_input: &[u64],
    channel_source_input: &[u64],
    families: &[HyperplaneFamily; 4],
) -> Fingerprint256 {
    Fingerprint256::new(
        block(bitmap_input, &families[0]),
        block(lattice_input, &families[1]),
        block(lineage_temporal_input, &families[2]),
        block(channel_source_input, &families[3]),
    )
}
