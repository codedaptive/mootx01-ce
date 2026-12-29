// hnsw_graph_maintenance/hnsw_graph_maintenance_for_in_memory_hnsw_graph_maintenance.rs
//
// `HNSWGraphMaintenance` for `InMemoryHNSWGraphMaintenance`.

use super::{HNSWGraphMaintenance, InMemoryHNSWGraphMaintenance};

impl HNSWGraphMaintenance for InMemoryHNSWGraphMaintenance {
    fn compact_float_index_tombstones(&mut self, now_epoch_secs: f64) -> bool {
        if self.fail_all {
            return false;
        }
        self.compact_calls.push(now_epoch_secs);
        true
    }

    fn reclaim_superseded_generations(&mut self, now_epoch_secs: f64) -> bool {
        if self.fail_all {
            return false;
        }
        self.reclaim_calls.push(now_epoch_secs);
        true
    }
}
