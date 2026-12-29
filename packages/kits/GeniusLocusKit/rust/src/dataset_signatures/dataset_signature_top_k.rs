// dataset_signatures/dataset_signature_top_k.rs — most-frequent values in each
// tier-2 column sketch.

/// Number of most-frequent values included in each column's tier-2 sketch.
///
/// Top-K values are derived from `sampled_rows` (not a separate query) and
/// sorted by canonical byte representation ascending for determinism. Changing
/// K changes the column signatures.
pub const DATASET_SIGNATURE_TOP_K: usize = 20;
