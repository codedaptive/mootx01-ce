//! `VectorStore`: last-wins dedup and the deferred pending-buffer flush.

use super::*;

impl VectorStore {
    /// Collapse records by the durable logical UNIQUE position, keeping only the
    /// final revision in an immediate batch or deferred burst. Model version is
    /// excluded so a version bump cannot leave both revisions searchable.
    pub(super) fn dedup_last_wins(
        records: Vec<(VectorRecordKey, Vec<u8>)>,
    ) -> Vec<(VectorRecordKey, Vec<u8>)> {
        if records.is_empty() {
            return records;
        }
        let mut last_index: std::collections::HashMap<VectorExactKey, usize> =
            std::collections::HashMap::with_capacity(records.len());
        for (i, (k, _)) in records.iter().enumerate() {
            last_index.insert(
                VectorExactKey::new(k.item_id.clone(), k.vector_index, k.model_id.clone()),
                i,
            );
        }
        // Collect the indices to keep (last occurrence per logical key), in order.
        let keep: Vec<bool> = records
            .iter()
            .enumerate()
            .map(|(i, (k, _))| {
                let pos =
                    VectorExactKey::new(k.item_id.clone(), k.vector_index, k.model_id.clone());
                last_index.get(&pos) == Some(&i)
            })
            .collect();
        records
            .into_iter()
            .zip(keep)
            .filter_map(|(rec, k)| if k { Some(rec) } else { None })
            .collect()
    }

    /// Intermediate flush for the memory-only deferred pending buffer.
    ///
    /// Called when `deferred_pending_records.len() > DEFERRED_PENDING_LIMIT`
    /// and no sidecar is present. Merges the current pending records into the
    /// resident index in one rebuild pass, then clears the buffer and reseeds
    /// `deferred_live_keys` from the new snapshot so replacement detection
    /// remains correct for subsequent writes.
    ///
    /// Keeps `deferred_index_active = true` and `deferred_index_dirty = true` —
    /// the deferred window is NOT ended; callers observe no change in mode.
    pub(super) fn flush_deferred_pending(state: &mut HotState) -> Result<(), SynapseKitError> {
        if state.deferred_pending_records.is_empty() {
            return Ok(());
        }
        let pending = std::mem::take(&mut state.deferred_pending_records);
        let cur = state.brute_force_index.array().clone();
        let merged = Self::merge_batch_into_snapshot(&cur, &Self::dedup_last_wins(pending));
        let (payloads, keys) = Self::array_to_payloads_keys(&merged);
        state.brute_force_index.build(&payloads, &keys)?;
        state.mih_index.build(&payloads, &keys)?;
        // Recompute live count and live key set authoritatively from the
        // merged snapshot so incremental drift is corrected before the next
        // batch arrives.
        let mut live_count: u32 = 0;
        let mut live_keys: std::collections::HashMap<
            VectorExactKey,
            std::collections::HashSet<VectorRecordKey>,
        > = std::collections::HashMap::new();
        for i in 0..merged.count {
            if !merged.is_tombstoned(i) {
                live_count += 1;
                let key = merged.keys[i].clone();
                let pos = VectorExactKey::new(
                    key.item_id.clone(),
                    key.vector_index,
                    key.model_id.clone(),
                );
                live_keys.entry(pos).or_default().insert(key);
            }
        }
        state.live_binary_count = live_count;
        // Replace the deferred live key set so the next batch's replacement
        // detection is based on what is actually in the rebuilt snapshot.
        state.deferred_live_keys = Some(live_keys);
        state.deferred_replaced_keys.clear();
        state.incremental_publication_count = 0;
        // deferred_index_active and deferred_index_dirty intentionally stay true.
        Ok(())
    }
}
