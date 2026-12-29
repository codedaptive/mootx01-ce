// hnsw_graph_maintenance/in_memory_hnsw_graph_maintenance.rs
//
// The `InMemoryHNSWGraphMaintenance` struct.

// ── In-memory test double ──────────────────────────────────────────────────

/// In-memory `HNSWGraphMaintenance` for tests. Records calls without touching a
/// live VectorStore.
///
/// There is no `clear_calls` field: the trait has no clear duty, so the
/// no-clear guarantee for ALPHA is enforced at compile time.
#[derive(Debug, Default)]
pub struct InMemoryHNSWGraphMaintenance {
    /// Timestamps of successful `compact_float_index_tombstones` calls, in call order.
    pub compact_calls: Vec<f64>,
    /// Timestamps of successful `reclaim_superseded_generations` calls, in call order.
    pub reclaim_calls: Vec<f64>,
    /// When true, all methods return `false` (simulates captured failures).
    pub fail_all: bool,
}
