//! `SCOPED_LSA_MAX_CELLS`.

/// Bounds the full document-by-term matrix of one wing build; never silently
/// removes rare terms. 2,000,000 cells is 8 MB of float32. The cap is shared
/// with the Swift port, so a wing builds in both or is refused in both with
/// `full_vocabulary_matrix_budget`. Builds read the budget in force through
/// `scoped_lsa_max_cells::max_cells`, which a test may lower on its own thread.
pub const SCOPED_LSA_MAX_CELLS: usize = 2_000_000;
