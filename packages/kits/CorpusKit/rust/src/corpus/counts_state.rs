// counts_state.rs: `CountsState`, a trainable slot's maintained-counts state.

use super::*;

/// A trainable slot's maintained-counts state: the accumulator plus its
/// document-count growth anchor. The doc count is tracked here (not read off the
/// provider) so it is uniform across RI/LSA, whose providers track
/// document count inconsistently.
pub(crate) struct CountsState {
    pub(crate) accumulator: Box<dyn TrainableEmbeddingBasis>,
    pub(crate) document_count: usize,
    /// The governor-facing vocabulary-growth anchor. Persisted on the counts
    /// row in the same transaction as every reference mutation, so the
    /// threshold decision is identical before and after a process restart.
    pub(crate) vocab_anchor: usize,
    /// Hashes of terms first observed after the published counts generation.
    /// ContentEngine persists these in identity-scoped references; standalone
    /// Corpus leaves the set empty and keeps the accumulator path.
    pub(crate) growth_term_digests: std::collections::BTreeSet<String>,
}
