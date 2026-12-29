//! `VectorStore`: mirroring binary writes into the resident lane.

use super::*;

impl VectorStore {
    /// Mirror freshly upserted binary rows into the resident array and both
    /// indexes on the write-behind path (sidecar marked dirty, written at the
    /// next `flush()`).
    ///
    /// Replacement is decided by logical position (item_id, vector_index,
    /// model_id), NOT by full key, so a changed model_version is still
    /// recognised as a replacement and the stale slot is tombstoned. Within
    /// `records` the last occurrence of a logical position wins. The
    /// brute-force index follows the store's resident cell rather than
    /// holding a snapshot of it: a snapshot is a full clone of the array, so
    /// every write would cost the size of the array and indexing would slow
    /// as the estate grows. Without a sidecar both indexes are updated
    /// directly.
    ///
    /// Runs with the state lock already held by the caller, whose guarded
    /// state is `state`: the single-row mirror runs it in the lock section
    /// that read the committed row.
    pub(super) fn mirror_binary_write_behind_locked(
        &self,
        state: &mut HotState,
        records: Vec<(VectorRecordKey, Vec<u8>)>,
    ) -> Result<(), SynapseKitError> {
        if records.is_empty() {
            return Ok(());
        }

        // Ensure both indexes are coherent before mutating.
        self.ensure_index_built_locked(state)?;
        let records = Self::dedup_last_wins(records);

        // Replacement detection through the live-key map: seeded from the
        // array once and maintained by every write, so a run of writes (the
        // encoder's fingerprint per drawer) never scans the array.
        Self::ensure_live_key_map(state);
        let mut stale: std::collections::HashSet<VectorRecordKey> = std::collections::HashSet::new();
        let mut new_positions: u32 = 0;
        if let Some(map) = state.deferred_live_keys.as_mut() {
            for (key, _) in &records {
                let pos = VectorExactKey::new(key.item_id.clone(), key.vector_index, key.model_id.clone());
                match map.get(&pos) {
                    Some(existing) if !existing.is_empty() => stale.extend(existing.iter().cloned()),
                    _ => new_positions += 1,
                }
                let mut live = std::collections::HashSet::new();
                live.insert(key.clone());
                map.insert(pos, live);
            }
        }

        if let Some(cell) = state.array_store.as_ref().map(|s| s.resident_cell().clone()) {
            // Sidecar path (write-behind): follow the store's cell first, so
            // the copy the index held from an earlier build is dropped before
            // the append; tombstone every prior slot for the logical
            // positions, append the new slots in one pass, and leave the
            // sidecar dirty. The sidecar is persisted at the next quiesce
            // point via `flush()`; crash safety is preserved by the
            // table-rebuild path (the `vectors` table is durable).
            state.brute_force_index.follow(&cell);
            if let Some(store) = state.array_store.as_mut() {
                store.tombstone_deferred(&stale);
                store.append_batch_deferred(&records)?;
            }
            // The MIH index is keyed by full key, so stale slots leave it by key.
            for stale_key in &stale {
                state.mih_index.remove(stale_key)?;
            }
        } else {
            // Memory-only path: BruteForceIndex::add tombstones only an
            // exact-key match, so stale slots (a changed model_version) are
            // removed explicitly first.
            for stale_key in &stale {
                state.brute_force_index.remove(stale_key)?;
                state.mih_index.remove(stale_key)?;
            }
            for (key, bytes) in &records {
                state.brute_force_index.add(key.clone(), Self::binary_payload(bytes))?;
            }
        }
        for (key, bytes) in &records {
            // The MIH index stays in sync via incremental add (upsert).
            state.mih_index.add(key.clone(), Self::binary_payload(bytes))?;
        }

        // Only new logical positions change the live count (upserts keep it).
        state.live_binary_count = state.live_binary_count.saturating_add(new_positions);
        Self::select_index(state);
        Ok(())
    }

    /// Retire every live binary slot at each logical position in
    /// `positions`: the change-of-kind half of a write whose committed row
    /// at the position is no longer binary (SPEC B-13h). The slots
    /// leave the resident array and both indexes, the positions leave the
    /// live-key map, and the live binary count drops by the slots retired.
    ///
    /// Remove matching pending records as well as installed slots. This does
    /// not enter publication while holding hot state: an owed publication needs
    /// its own gated storage read, whose lock order is publication → storage → state.
    /// An unbuilt binary index will read the surviving rows on its first build.
    pub(super) fn retire_binary_positions_locked(
        state: &mut HotState,
        positions: &[VectorExactKey],
    ) -> Result<(), SynapseKitError> {
        if positions.is_empty() || !state.index_built {
            return Ok(());
        }
        let positions: std::collections::HashSet<_> = positions.iter().cloned().collect();
        state.deferred_pending_records.retain(|(key, _)| !positions.contains(
            &VectorExactKey::new(key.item_id.clone(), key.vector_index, key.model_id.clone())));
        let pending: std::collections::HashSet<_> = positions.iter().flat_map(|pos|
            state.deferred_live_keys.as_ref().and_then(|map| map.get(pos))
                .into_iter().flatten().cloned()).collect();
        if let Some(store) = state.array_store.as_mut() { store.tombstone_deferred(&pending); }
        state.deferred_replaced_keys.extend(pending);
        let mut removed: u32 = 0;
        for pos in &positions {
            removed += Self::tombstone_resident_matching(state, &pos.item_id, |k| {
                k.vector_index == pos.vector_index && k.model_id == pos.model_id
            })?;
            if let Some(map) = state.deferred_live_keys.as_mut() {
                map.remove(pos);
            }
        }
        if state.deferred_index_dirty {
            if let Some(map) = &state.deferred_live_keys {
                state.live_binary_count = u32::try_from(map.len())
                    .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            }
        } else {
            state.live_binary_count = state.live_binary_count.saturating_sub(removed);
        }
        Self::select_index(state);
        Ok(())
    }
}
