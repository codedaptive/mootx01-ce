//! `ResidentVectorArray`: the model run table (runs, scan sizes, fragmentation,
//! building and extending the table).

use super::*;

impl ResidentVectorArray {
    /// The slot ranges of `model_id`: its runs, in slot order. Empty when the
    /// model has no slot. Every slot in a returned range holds `model_id`
    /// (live or tombstoned), so a model-scoped scan walks only these ranges.
    pub fn model_runs<'a>(
        &'a self,
        model_id: &'a str,
    ) -> impl Iterator<Item = std::ops::Range<usize>> + 'a {
        self.model_partitions
            .iter()
            .filter(move |p| p.model_id == model_id)
            .map(ModelPartitionEntry::range)
    }

    /// Slots a scan scoped to `model_id` visits, tombstoned ones included:
    /// the total length of the model's runs. With each model's slots laid out
    /// together this is the model's own slot count, and the sum over all models
    /// is `count`.
    pub fn model_scan_slot_count(&self, model_id: &str) -> usize {
        self.model_runs(model_id).map(|r| r.len()).sum()
    }

    /// True when the run table has grown past what a scan should walk to find
    /// one model's slots: more runs than `MODEL_RUN_FLOOR` and more than one
    /// per `MODEL_RUN_SLOTS_PER_RUN` slots. A fresh or compacted array has one
    /// run per model; interleaved single-record appends add runs. The owner
    /// answers a true result by compacting (`compacted`).
    pub fn is_fragmented(&self) -> bool {
        let runs = self.model_partitions.len();
        runs > MODEL_RUN_FLOOR && runs > self.count / MODEL_RUN_SLOTS_PER_RUN
    }

    /// The run table of `keys`: one run per maximal stretch of consecutive
    /// slots that share a model. The reference every incremental update
    /// (`extend_partitions`) must equal.
    pub fn build_partitions(keys: &[VectorRecordKey]) -> Vec<ModelPartitionEntry> {
        let mut runs = Vec::new();
        Self::extend_partitions(&mut runs, keys, 0);
        runs
    }

    /// Bring `runs`, the run table of `keys[..start]`, up to date for all of
    /// `keys`: the slots `start..` were appended. A slot of the model that ends
    /// the table extends that run; any other model opens a new run. Costs the
    /// appended slots, not the array.
    pub fn extend_partitions(
        runs: &mut Vec<ModelPartitionEntry>,
        keys: &[VectorRecordKey],
        start: usize,
    ) {
        for (idx, key) in keys.iter().enumerate().skip(start) {
            match runs.last_mut() {
                Some(last) if last.model_id == key.model_id => last.end = idx + 1,
                _ => runs.push(ModelPartitionEntry::new(key.model_id.clone(), idx, idx + 1)),
            }
        }
    }
}
