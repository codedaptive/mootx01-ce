//! `ClassificationResult`: how an import plan classifies a seed file's
//! records (Swift `ClassificationResult`).
//!
//! No test file of its own: a plain record with no behaviour;
//! classify_import_bytes_tests.rs checks every field it fills.

/// The per-category record counts of one seed file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassificationResult {
    /// Every element of `records`.
    pub candidate_count: usize,
    /// Schema-valid, and its lineage is not in the estate.
    pub recognized_count: usize,
    /// Its lineage is already in the estate.
    pub duplicate_count: usize,
    /// Fails the schema; an unrecognized file counts as one.
    pub invalid_count: usize,
    /// Repeats an id seen earlier in the file.
    pub conflict_count: usize,
    /// Always 0: import applies no policy exclusion.
    pub policy_exclusion_count: usize,
    /// The file is a MOOT JSON seed file.
    pub format_valid: bool,
}
