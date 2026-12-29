//! What one canonical payload convergence pass did.

/// What one convergence pass did. Every `kg_fact_canonical_values` row is
/// counted exactly once.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CanonicalPayloadConvergenceReport {
    /// Rows read.
    pub examined: usize,
    /// Rust-format rows rewritten in the shared format.
    pub rewritten: usize,
    /// Rows already in the shared format; left unchanged.
    pub current: usize,
    /// Every other row (neither format, an earlier-format value the upgrade
    /// cannot convert or whose identity columns disagree with it, or a
    /// non-text fact id); left unchanged, and readers skip it.
    pub unreadable: usize,
}
