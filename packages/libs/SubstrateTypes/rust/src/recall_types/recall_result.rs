use super::{DistanceBreakdown, RecallScore};

/// A ranked recall result.
///
/// Carries the ranked list of (RowId, score) pairs, a per-component
/// distance breakdown (all-zero when the primitive supplies none), an
/// optional confidence interval, and the primitive's name for composition
/// tracking.
#[derive(Debug, Clone)]
pub struct RecallResult {
    /// Rows in descending score order.
    pub rows: Vec<RecallScore>,
    /// Per-component attribution. Defaults to all-zero when the
    /// primitive does not supply attribution.
    pub breakdown: DistanceBreakdown,
    /// Optional [lower, upper] confidence interval on the scores.
    pub confidence_interval: Option<(f32, f32)>,
    /// Name of the recall primitive that produced this result. Used
    /// by RRF / MMR composition to track provenance.
    pub primitive_name: String,
}
