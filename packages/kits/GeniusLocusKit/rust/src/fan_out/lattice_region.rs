// fan_out/lattice_region.rs — LatticeRegion, the closed lattice interval a
// fan-out query selects by.

/// A closed integer interval `[low, high]` over the lattice axis.
/// Closed on both ends so a single-point region `[k, k]` is
/// meaningful — useful for pinpoint reads and unit tests. Per
/// GENIUSLOCUSKIT_SPEC § 5 B-4.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LatticeRegion {
    pub low: i64,
    pub high: i64,
}

impl LatticeRegion {
    pub fn new(low: i64, high: i64) -> Self {
        Self { low, high }
    }
}
