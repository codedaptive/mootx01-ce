//! `MiningThresholds`: Minimum-metric gates a candidate rule must clear to be emitted.

/// Minimum-metric gates a candidate rule must clear to be emitted.
/// A rule passes when `support >= min_support` AND
/// `confidence >= min_confidence`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MiningThresholds {
    pub min_support: f64,
    pub min_confidence: f64,
}
