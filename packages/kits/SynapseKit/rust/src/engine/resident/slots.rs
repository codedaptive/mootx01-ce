//! `ResidentVectorArray`: construction, slot reads, tombstone checks and compaction.

use super::*;

impl ResidentVectorArray {
    /// Construct an empty array for the given kind and stride.
    pub fn empty(kind: VectorKind, stride: usize) -> Self {
        ResidentVectorArray {
            kind,
            stride,
            count: 0,
            storage: Vec::new(),
            keys: Vec::new(),
            model_partitions: Vec::new(),
            tombstones: Vec::new(),
        }
    }

    /// Number of live (non-tombstoned) slots in this array.
    ///
    /// Counted from the tombstone bitmap, one slot at a time (O(count)).
    /// Used by stale detection in `VectorStore.ensure_index_built_locked`
    /// to compare the sidecar live count against the table binary-row
    /// count — both represent the number of live records, so a match means
    /// the sidecar is up-to-date.
    ///
    /// Also written to the sidecar header's `live_count` field on save;
    /// on load the field is read and discarded — stale detection recomputes
    /// live count from the tombstone bitmap.
    pub fn live_count(&self) -> usize {
        (0..self.count).filter(|&i| !self.is_tombstoned(i)).count()
    }

    /// Return the byte slice for slot `i`. Panics if `i >= count`.
    pub fn vector_bytes(&self, i: usize) -> &[u8] {
        let start = i * self.stride;
        &self.storage[start..start + self.stride]
    }

    /// Return true if slot `i` is tombstoned (logically deleted).
    pub fn is_tombstoned(&self, i: usize) -> bool {
        let word = i / 64;
        let bit = i % 64;
        if word >= self.tombstones.len() {
            false
        } else {
            (self.tombstones[word] >> bit) & 1 == 1
        }
    }

    /// A copy holding only the live slots, grouped by model: slots ordered by
    /// `(model_id, key)`, so each model is one run and the output does not
    /// depend on the order the slots were appended in. The tombstone bitset of
    /// the copy is clear.
    pub fn compacted(&self) -> ResidentVectorArray {
        let mut live: Vec<usize> = (0..self.count).filter(|&i| !self.is_tombstoned(i)).collect();
        live.sort_by(|&a, &b| {
            self.keys[a]
                .model_id
                .cmp(&self.keys[b].model_id)
                .then_with(|| self.keys[a].cmp(&self.keys[b]))
        });
        let count = live.len();
        let mut storage = Vec::with_capacity(count * self.stride);
        let mut keys = Vec::with_capacity(count);
        for &slot in &live {
            storage.extend_from_slice(self.vector_bytes(slot));
            keys.push(self.keys[slot].clone());
        }
        ResidentVectorArray {
            kind: self.kind,
            stride: self.stride,
            count,
            storage,
            model_partitions: Self::build_partitions(&keys),
            keys,
            tombstones: vec![0u64; (count + 63) / 64],
        }
    }
}
