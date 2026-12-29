use super::CooccurrenceKey;

/// Co-occurrence matrix: sorted counts for ordered (field, value) pairs. New/default is empty.
/// Nonzero `increment`/`apply_row` updates drop cells reaching zero; zero deltas are no-ops.
/// Wire decoding preserves zero-count cells.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MatrixO {
    /// Sorted (by key.packed ascending) list of stored cells.
    pub(super) entries: Vec<(CooccurrenceKey, i64)>,
}
