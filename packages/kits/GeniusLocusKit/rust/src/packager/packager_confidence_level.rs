// packager/packager_confidence_level.rs — the gate verdict.

/// The gate verdict after evaluating the four gate signals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackagerConfidenceLevel {
    Confident,
    Intermediate,
    Weak,
}
