//! The distilled-recall discrimination level.

// MARK: - Output types

/// How well the top result separates from the rest of the ranked list.
///
/// Defined here because AriaMcpKit is downstream of CognitionKit. Thresholds:
/// HIGH_MARGIN = 0.25, LOW_MARGIN = 0.05, LOW_SPREAD = 0.15, computed over the
/// search scores (the exact-search ranking signal).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistilledDiscriminationLevel {
    /// Fewer than two results — nothing to compare.
    Single,
    /// Top result is clearly separated from the second (topGap >= 0.25).
    High,
    /// Partial separation — some evidence of a best hit.
    Medium,
    /// Top results within epsilon — effectively unranked.
    Low,
}
