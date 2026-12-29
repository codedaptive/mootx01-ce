//! `SWAP_HNSW_REBUILD_ATTEMPTS`: the HNSW rebuild attempts a swap makes per model.

/// Rebuild attempts `publish_shadow_generation` makes for each model it
/// swaps (SPEC B-13h). An attempt the install guard abandons
/// is retried with a fresh flip epoch and membership stamp; once this many
/// have abandoned, the swap itself installs and persists no graph for the
/// model, the exact index answers its queries, and a later standalone
/// `rebuild_hnsw_index` or the model's next swap may still build one. A
/// standalone `rebuild_hnsw_index` makes one attempt.
pub(super) const SWAP_HNSW_REBUILD_ATTEMPTS: usize = 3;
