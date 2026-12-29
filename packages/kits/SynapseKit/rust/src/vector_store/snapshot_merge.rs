//! `VectorStore`: merging a batch into the resident snapshot, and its counters.

use super::*;

impl VectorStore {
    /// Merge a batch of (key, bytes) records into a snapshot in one pass.
    ///
    /// Used by memory-only immediate writes, full publication and pending flushes.
    /// Snapshot slots at a batch record's logical position are tombstoned across
    /// all model versions: the durable UNIQUE key excludes model_version (SPEC B-3e).
    /// New slots are appended after the existing storage. Produces a single array
    /// the indexes build from once — no per-row array clone. The slots stay in
    /// append order with a run table that describes exactly that order; `build`
    /// on the indexes lays the live records out by model.
    pub(super) fn merge_batch_into_snapshot(
        snapshot: &crate::engine::resident::ResidentVectorArray,
        records: &[(VectorRecordKey, Vec<u8>)],
    ) -> crate::engine::resident::ResidentVectorArray {
        use crate::engine::resident::ResidentVectorArray;
        let replaced: std::collections::HashSet<VectorExactKey> = records
            .iter()
            .map(|(k, _)| VectorExactKey::new(k.item_id.clone(), k.vector_index, k.model_id.clone()))
            .collect();
        let mut new_tombstones = snapshot.tombstones.clone();
        for slot_idx in 0..snapshot.count {
            let key = &snapshot.keys[slot_idx];
            let position = VectorExactKey::new(
                key.item_id.clone(),
                key.vector_index,
                key.model_id.clone(),
            );
            if replaced.contains(&position) {
                let w = slot_idx / 64;
                let b = slot_idx % 64;
                while new_tombstones.len() <= w {
                    new_tombstones.push(0);
                }
                new_tombstones[w] |= 1u64 << b;
            }
        }

        let mut new_storage = snapshot.storage.clone();
        new_storage.reserve(records.len() * snapshot.stride);
        let mut new_keys = snapshot.keys.clone();
        new_keys.reserve(records.len());
        for (k, bytes) in records {
            new_storage.extend_from_slice(bytes);
            new_keys.push(k.clone());
        }

        let new_count = new_keys.len();
        let words_needed = (new_count + 63) / 64;
        while new_tombstones.len() < words_needed {
            new_tombstones.push(0);
        }
        let new_partitions = ResidentVectorArray::build_partitions(&new_keys);
        ResidentVectorArray {
            kind: snapshot.kind,
            stride: snapshot.stride,
            count: new_count,
            storage: new_storage,
            keys: new_keys,
            model_partitions: new_partitions,
            tombstones: new_tombstones,
        }
    }

    /// The resident binary array the brute-force index scans, for tests that
    /// pin the array and its partition table against a full rebuild.
    pub fn resident_snapshot_for_testing(&self) -> crate::engine::resident::ResidentVectorArray {
        let state = self.state.lock().expect("VectorStore: index mutex poisoned");
        let snapshot = state.brute_force_index.array().clone();
        snapshot
    }

    /// Number of on-disk sidecar writes performed by the resident store.
    ///
    /// Test instrumentation for the import-scale regression test. Returns 0
    /// when there is no sidecar (memory-only store).
    pub fn sidecar_write_count(&self) -> usize {
        let state = self.state.lock().unwrap();
        state
            .array_store
            .as_ref()
            .map(|s| s.sidecar_write_count())
            .unwrap_or(0)
    }
}
