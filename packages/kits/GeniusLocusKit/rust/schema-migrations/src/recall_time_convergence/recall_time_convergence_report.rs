//! What one recall time convergence pass did.

/// What one convergence pass did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RecallTimeConvergenceReport {
    /// Recall-trace rows in the estate.
    pub examined: usize,
    /// Whole-second rows rewritten in the millisecond form.
    pub rewritten: usize,
    /// Rows of the whole-second length whose text the reader refuses; left
    /// unchanged.
    pub unreadable: usize,
}
