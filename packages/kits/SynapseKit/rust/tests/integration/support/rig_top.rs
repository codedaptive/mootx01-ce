//! `Rig::top` for the shadow mutation rig: the best binary hit a test reads to
//! see what the store serves. Copied from
//! tests/shadow_mutation_transaction_tests/rig_writes.rs for the reason support.rs
//! states.

use super::shadow_mutation_rig::{engram, Rig};

impl Rig {
    /// The best binary hit for engram `seed`: (item, distance, generation).
    pub(crate) fn top(&self, model: &str, seed: usize) -> Option<(String, i32, i64)> {
        self.store
            .find_nearest(&engram(seed), model, 1)
            .expect("find_nearest")
            .into_iter()
            .next()
            .map(|hit| (hit.item_id, hit.distance, hit.generation))
    }
}
