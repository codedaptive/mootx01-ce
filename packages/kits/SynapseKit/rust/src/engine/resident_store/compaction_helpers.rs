//! `ResidentArrayStore`: the tombstone ratio, the compaction test, the tombstone bit and
//! array building.

use super::*;

impl ResidentArrayStore {
    // ── Helpers ───────────────────────────────────────────────────────────

    fn tombstone_ratio(&self) -> f64 {
        let array = self.cell.read();
        let total = array.count;
        if total == 0 {
            return 0.0;
        }
        let dead: usize = array.tombstones.iter().map(|w| w.count_ones() as usize).sum();
        dead as f64 / total as f64
    }

    /// True when the array should be compacted: the tombstone ratio is over
    /// the threshold, or the models' runs have scattered past what a scan
    /// should walk (`ResidentVectorArray::is_fragmented`).
    pub(super) fn needs_compaction(&self) -> bool {
        self.tombstone_ratio() > self.compaction_threshold || self.cell.read().is_fragmented()
    }

    pub(super) fn set_tombstone_bit(words: &mut Vec<u64>, slot: usize) {
        let w = slot / 64;
        let b = slot % 64;
        while words.len() <= w {
            words.push(0);
        }
        words[w] |= 1u64 << b;
    }

    /// An array holding `records`, grouped by model: the records of one model
    /// sit together in their input order, so each model is one run.
    pub(super) fn build_array(
        records: &[(VectorRecordKey, Vec<u8>)],
        kind: VectorKind,
        stride: usize,
    ) -> ResidentVectorArray {
        let count = records.len();
        let mut storage = Vec::with_capacity(count * stride);
        let mut keys = Vec::with_capacity(count);
        for &i in &model_major_order(records, |r| r.0.model_id.as_str()) {
            let (key, bytes) = &records[i];
            storage.extend_from_slice(bytes);
            keys.push(key.clone());
        }
        let tombstones = vec![0u64; (count + 63) / 64];
        let partitions = ResidentVectorArray::build_partitions(&keys);
        ResidentVectorArray {
            kind, stride, count, storage, keys,
            model_partitions: partitions,
            tombstones,
        }
    }
}
