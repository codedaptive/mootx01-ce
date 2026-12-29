//! The rig's ordinary writes and its binary reads of what the store serves.

use super::*;

impl Rig {
    pub(super) fn begin(&self, model: &str) -> i64 {
        self.store.begin_shadow_generation(&[model]).expect("ordinary begin")[model]
    }

    pub(super) fn add(&self, batch: &[VectorPayloadInput]) {
        self.store.add_payloads(batch).expect("ordinary write");
    }

    /// Commits base serving rows for `model` and publishes them.
    pub(super) fn publish_base(&self, model: &str, prefix: &str, seed: usize, count: usize) {
        self.add(&inputs(model, prefix, seed, count));
        self.store.publish_resident_index().expect("publish base rows");
    }

    /// Stages `batch` through the ordinary route in a caller transaction, which commits.
    pub(super) fn stage_committed(&self, batch: &[VectorPayloadInput]) {
        self.storage
            .transaction(IsolationLevel::ReadCommitted, &mut |txn: &dyn StorageTransaction| {
                self.store.add_payloads_into(batch, &txn.row_store()).expect("stage in caller transaction");
                Ok(())
            })
            .expect("caller transaction commits");
    }

    /// The best binary hit for engram `seed`: (item, distance, generation).
    pub(super) fn top(&self, model: &str, seed: usize) -> Option<(String, i32, i64)> {
        self.store
            .find_nearest(&engram(seed), model, 1)
            .expect("find_nearest")
            .into_iter()
            .next()
            .map(|hit| (hit.item_id, hit.distance, hit.generation))
    }

    /// Every served binary hit for `model`: (item, generation), sorted.
    pub(super) fn served(&self, model: &str) -> Vec<(String, i64)> {
        let mut hits: Vec<(String, i64)> = self
            .store
            .find_nearest(&engram(0), model, 4_096)
            .expect("find_nearest")
            .into_iter()
            .map(|hit| (hit.item_id, hit.generation))
            .collect();
        hits.sort();
        hits
    }
}
