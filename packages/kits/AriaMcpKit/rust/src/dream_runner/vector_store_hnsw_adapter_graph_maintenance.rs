//! `VectorStoreHNSWAdapter`'s `HNSWGraphMaintenance` impl: each duty delegates to the `VectorStore`.

use neuron_kit::HNSWGraphMaintenance;

use super::VectorStoreHNSWAdapter;

impl HNSWGraphMaintenance for VectorStoreHNSWAdapter {
    /// Compact HNSW tombstones across all active graph partitions (BETA duty).
    // Float index duty: the float index lane is always active.
    fn compact_float_index_tombstones(&mut self, _now_epoch_secs: f64) -> bool {
        self.0.compact_all_hnsw_tombstones().is_ok()
    }

    /// Delete vector rows whose generation is neither the serving generation
    /// nor an active 'building' shadow for all models (BETA duty).
    ///
    /// `None` batch limit = unbounded pass; idempotent and safe to call
    /// repeatedly. Non-fatal on failure. It frees storage.
    /// `VectorStore::get_vector`/`get_payload`, `vectors_for_item_ids` and
    /// nearest-neighbour search serve only the serving generation;
    /// `vectors_for_item` does not filter by generation and returns a
    /// superseded row until this runs.
    fn reclaim_superseded_generations(&mut self, _now_epoch_secs: f64) -> bool {
        self.0.reclaim_superseded_generations(None).is_ok()
    }
}
