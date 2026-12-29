//! `BruteForceIndex`: the per-item slot map and the lookups that use it.

use super::*;

impl BruteForceIndex {
    /// The per-item live-slot map, built from the array on first use (and
    /// again when the followed store has changed the array since it was built).
    fn ensure_slot_map(&mut self) -> &mut HashMap<String, Vec<usize>> {
        if let Some(cell) = &self.followed {
            if cell.generation() != self.slot_map_generation {
                self.live_slots_by_item = None;
            }
        }
        if self.live_slots_by_item.is_none() {
            let generation = self.followed.as_ref().map_or(0, |c| c.generation());
            let mut built: HashMap<String, Vec<usize>> = HashMap::new();
            {
                let arr = self.array();
                for idx in 0..arr.count {
                    if !arr.is_tombstoned(idx) {
                        built.entry(arr.keys[idx].item_id.clone()).or_default().push(idx);
                    }
                }
            }
            self.live_slots_by_item = Some(built);
            self.slot_map_generation = generation;
            self.slot_map_build_count += 1;
        }
        self.live_slots_by_item.as_mut().unwrap()
    }

    /// The full keys of every live slot whose `item_id` is `item_id`.
    ///
    /// Resolves a `(item_id, vector_index, model_id)` position to the
    /// `VectorRecordKey`s (which carry `model_version`) stored under it
    /// without copying or scanning the array. The caller filters the
    /// returned keys on `vector_index` / `model_id`.
    pub fn live_keys_for_item(&mut self, item_id: &str) -> Vec<VectorRecordKey> {
        let slots: Vec<usize> = self.ensure_slot_map().get(item_id).cloned().unwrap_or_default();
        let arr = self.array();
        slots.into_iter().map(|s| arr.keys[s].clone()).collect()
    }

    /// How many times the per-item slot map was built (test instrumentation).
    pub fn slot_map_build_count_for_testing(&self) -> usize {
        self.slot_map_build_count
    }

    /// The live slots holding exactly `key`, via the per-item slot map.
    pub(super) fn live_slots_of_key(&mut self, key: &VectorRecordKey) -> Vec<usize> {
        let candidates: Vec<usize> =
            self.ensure_slot_map().get(&key.item_id).cloned().unwrap_or_default();
        let arr = self.array();
        candidates.into_iter().filter(|&s| &arr.keys[s] == key).collect()
    }

    /// Drop `slots` from the item's entry, removing the entry when empty.
    pub(super) fn forget_slots(map: &mut HashMap<String, Vec<usize>>, item_id: &str, slots: &[usize]) {
        if let Some(entry) = map.get_mut(item_id) {
            entry.retain(|s| !slots.contains(s));
            if entry.is_empty() {
                map.remove(item_id);
            }
        }
    }
}
