// hnsw_graph_maintenance/in_memory_hnsw_graph_maintenance_impl.rs
//
// Inherent impl of `InMemoryHNSWGraphMaintenance`.

use super::InMemoryHNSWGraphMaintenance;

impl InMemoryHNSWGraphMaintenance {
    /// Construct a maintenance fake with no failures.
    pub fn new() -> Self {
        Self::default()
    }

    /// Construct a maintenance fake whose every call fails.
    pub fn failing() -> Self {
        Self { fail_all: true, ..Default::default() }
    }
}
