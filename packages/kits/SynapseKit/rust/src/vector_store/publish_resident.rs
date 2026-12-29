//! `VectorStore`: publishing the resident index and `flush`.

use super::*;

impl VectorStore {
    /// `publish_resident_index` with the state lock already held by the
    /// caller, whose guarded state is `state`.
    pub(super) fn publish_resident_index_locked(state: &mut HotState) -> Result<(), SynapseKitError> {
        let was_dirty = state.deferred_index_dirty;
        if was_dirty { Self::mark_publication_owed_locked(state, None); }
        state.deferred_index_active = false;
        state.deferred_index_dirty = false;
        let pending = std::mem::take(&mut state.deferred_pending_records);
        let replaced = std::mem::take(&mut state.deferred_replaced_keys);
        if !was_dirty {
            return Ok(());
        }
        // The window's one sidecar write.
        if let Some(store) = state.array_store.as_mut() {
            store.flush()?;
        }
        let delta = Self::dedup_last_wins(pending);
        if delta.len() <= INCREMENTAL_PUBLISH_LIMIT
            && state.incremental_publication_count < INCREMENTAL_COMPACTION_INTERVAL
        {
            if state.array_store.is_some() {
                // The array store already holds the window's appends and
                // tombstones; the brute-force index scans that array, so it
                // takes the snapshot instead of re-adding every record, which
                // clones its array per add.
                let snap = state.array_store.as_ref().unwrap().snapshot();
                state.brute_force_index.replace_array(snap);
            } else {
                for key in &replaced {
                    state.brute_force_index.remove(key)?;
                }
                for (key, bytes) in &delta {
                    state.brute_force_index.add(key.clone(), VectorPayload {
                        kind: VectorKind::Binary, dim: 256, bytes: bytes.clone(), scale: None,
                    })?;
                }
            }
            for key in &replaced {
                state.mih_index.remove(key)?;
            }
            for (key, bytes) in delta {
                state.mih_index.add(key, VectorPayload {
                    kind: VectorKind::Binary, dim: 256, bytes, scale: None,
                })?;
            }
            state.incremental_publication_count += 1;
            Self::select_index(state);
            state.publication_owed = false;
            state.publication_owed_models = None;
            return Ok(());
        }
        let snap = if state.array_store.is_some() {
            // Sidecar path: the records were staged into the array store.
            state.array_store.as_ref().unwrap().snapshot()
        } else {
            // Memory-only: merge the last revision of each logical position into
            // the current resident snapshot in one pass, replacing every matching
            // slot regardless of model_version (the durable UNIQUE key excludes it,
            // SPEC B-3e). The snapshot may already include records flushed during
            // the window. Dedup keeps only the final appended revision per position.
            let cur = state.brute_force_index.array().clone();
            Self::merge_batch_into_snapshot(&cur, &delta)
        };
        let (payloads, keys) = Self::array_to_payloads_keys(&snap);
        state.brute_force_index.build(&payloads, &keys)?;
        state.mih_index.build(&payloads, &keys)?;
        // Recompute the live count authoritatively from the final snapshot so any
        // incremental drift over the window is corrected.
        let live = (0..snap.count).filter(|&i| !snap.is_tombstoned(i)).count() as u32;
        state.live_binary_count = live;
        state.incremental_publication_count = 0;
        Self::select_index(state);
        state.publication_owed = false;
        state.publication_owed_models = None;
        Ok(())
    }

    /// Publish any in-flight deferred-index burst before a mutate-against-index
    /// operation (delete) so the resident index reflects every appended vector
    /// before we tombstone against it. No-op when no burst is dirty.
    pub(super) fn publish_if_deferred_dirty(&self) -> Result<(), SynapseKitError> {
        let dirty = {
            let state = self.state.lock().map_err(|_| {
                SynapseKitError::StoreUnavailable("VectorStore: index mutex poisoned".into())
            })?;
            state.deferred_index_dirty
        };
        if dirty {
            self.publish_resident_index()?;
        }
        Ok(())
    }

    /// Flush any pending write-behind sidecar mutation to disk.
    ///
    /// The single `add_payload` binary path is write-behind: it
    /// mutates the in-memory resident array and marks the sidecar dirty
    /// without writing. Callers persist by calling `flush()` at a quiesce
    /// point. No-op when there is no sidecar or nothing is dirty. Crash safety
    /// does not depend on flush: the `vectors` table is the durable source and
    /// the sidecar is rebuilt on the next open if it is stale.
    pub fn flush(&self) -> Result<(), SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        // Persist HNSW partitions grown by write mirrors or reconciled loads before the binary sidecar.
        // Drain the dirty set with the lock held, then release it before I/O so we
        // do not hold the mutex across SQLite writes.
        let dirty: std::collections::HashSet<String> = {
            let mut state = self.state.lock().map_err(|_| {
                SynapseKitError::StoreUnavailable("VectorStore: index mutex poisoned".into())
            })?;
            std::mem::take(&mut state.hnsw_graph_dirty)
        };
        for model_id in &dirty {
            self.persist_hnsw_graph(model_id)?;
        }

        let mut state = self.state.lock().map_err(|_| {
            SynapseKitError::StoreUnavailable("VectorStore: index mutex poisoned".into())
        })?;
        if let Some(ref mut store) = state.array_store {
            store.flush()?;
        }
        Ok(())
    }
}
