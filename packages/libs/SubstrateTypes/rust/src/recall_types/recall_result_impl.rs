use super::{DistanceBreakdown, RecallResult, RecallScore};

impl RecallResult {
    /// Build a result with an explicit breakdown and confidence interval. `rows` is
    /// stored in the order given; nothing is sorted here.
    pub fn new(
        rows: Vec<RecallScore>,
        breakdown: DistanceBreakdown,
        confidence_interval: Option<(f32, f32)>,
        primitive_name: impl Into<String>,
    ) -> Self {
        Self {
            rows,
            breakdown,
            confidence_interval,
            primitive_name: primitive_name.into(),
        }
    }

    /// Convenience constructor with default (zero) breakdown and no
    /// confidence interval.
    pub fn simple(rows: Vec<RecallScore>, primitive_name: impl Into<String>) -> Self {
        Self::new(rows, DistanceBreakdown::ZERO, None, primitive_name)
    }
}
