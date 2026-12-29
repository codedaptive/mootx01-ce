use super::CausalityKey;

/// Temporal causality matrix: sorted sparse counts over (source, target, lag bucket) keys.
/// New/default is empty. Nonzero `increment`/`apply_pair` updates drop cells reaching zero;
/// zero-delta updates are no-ops, and wire decoding preserves zero-count cells.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MatrixT {
    /// Sorted (by `key.packed()` ascending) stored cells.
    pub(super) entries: Vec<(CausalityKey, i64)>,
}
