// cursor_counters.rs: `CursorCounters`, the test-only per-cursor work counters of `InvertedIndex::top_k_counting`; it re-exports `QueryWork` from `query_work.rs`.

#[cfg(test)]
pub(super) use super::query_work::QueryWork;

#[cfg(test)]
#[derive(Debug, Default)]
pub(super) struct CursorCounters {
    /// Block lookups (`covering_block` calls).
    pub(super) block_lookups: std::cell::Cell<usize>,
    /// Block-last-id comparisons made by every block lookup (`covering_block`).
    pub(super) boundary_comparisons: std::cell::Cell<usize>,
    /// Cursor moves: every `advance` and every `seek` that changes position.
    pub(super) posting_steps: std::cell::Cell<usize>,
}
