// drift_rate.rs — DriftRate, the decay schedule speed of custody mode 3.

/// Drift rate for custody mode 3's decay schedule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DriftRate {
    Slow,
    Moderate,
    Fast,
}
