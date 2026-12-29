/// Per-component distance contributions for a recall result.
///
/// Each contribution is in [0, 1] after normalization. Used to
/// surface "why this row matched" to downstream consumers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DistanceBreakdown {
    /// Lattice (UDC tree) contribution in [0, 1].
    pub lattice_contribution: f32,
    /// Fingerprint (Hamming) contribution in [0, 1].
    pub fingerprint_contribution: f32,
    /// Temporal (HLC distance) contribution in [0, 1].
    pub temporal_contribution: f32,
    /// Bitmap predicate contribution in [0, 1].
    pub bitmap_contribution: f32,
}
