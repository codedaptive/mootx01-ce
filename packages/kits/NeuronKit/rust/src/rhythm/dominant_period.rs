// rhythm/dominant_period.rs
//
// The `DominantPeriod` struct.

/// One dominant periodic component extracted from the activity series.
#[derive(Debug, Clone, PartialEq)]
pub struct DominantPeriod {
    /// Duration of the dominant cycle in seconds.
    pub period_seconds: f64,
    /// Fraction of total AC spectral energy in this period (0.0–1.0).
    pub relative_magnitude: f64,
}
