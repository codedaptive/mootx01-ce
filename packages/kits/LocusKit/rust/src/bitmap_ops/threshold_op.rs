// ---------------------------------------------------------------------------
// Threshold-compare
// ---------------------------------------------------------------------------

/// Comparison operators used by [`threshold_compare`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThresholdOp {
    /// Field value is strictly less than `value`. Used for threshold
    /// comparisons on continuous fields (e.g. trust, sensitivity).
    LessThan,
    /// Field value is less than or equal to `value`.
    LessThanOrEqual,
    /// Field value is greater than or equal to `value`. Used for
    /// threshold comparisons on continuous fields (e.g. trust, confidence).
    GreaterThanOrEqual,
}
