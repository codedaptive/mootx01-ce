// brain/fingerprint_lane/min_intra_item_units.rs — the unit count that sends
// an item down the intra-item matrix path.

/// Minimum number of reduction units (sentences) an item needs to take the
/// intra-item MATRIX path. With fewer than three units every feature has
/// df = 1.0, so every pairwise PMI is 0 and the coherence graph fragments —
/// a shorter item takes the probe construction instead.
pub const MIN_INTRA_ITEM_UNITS: usize = 3;
