//! `VectorStore`: rebuilding the binary resident array from the table.

use super::*;

impl VectorStore {
    /// Rebuild the resident BINARY index (sidecar array + BruteForce + MIH) from
    /// the durable `vectors` table in ONE pass. Used only by the batch re-embed
    /// path. Unlike `ensure_index_built_locked` it does NOT trust the sidecar
    /// live-count (a re-embed replaces every vector with the SAME row count, so a
    /// count check would wrongly keep the stale sidecar) — it always reads the
    /// table. Must be called with the state mutex held.
    ///
    /// Scoped to serving-generation rows only: a rebuild while a shadow build is
    /// in flight must not load shadow-generation vectors into the resident index
    /// The generation predicate is derived from the durable
    /// vector_generations registry (not the in-memory cache) so a fresh reopen
    /// with an empty cache still uses the correct serving generation.
    pub(super) fn rebuild_binary_index_from_table_locked(
        &self,
        state: &mut HotState,
    ) -> Result<(), SynapseKitError> {
        let reg_rows = self
            .storage
            .row_store()
            .query("vector_generations", Some(&StoragePredicate::IsTrue), &[], None, None)
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        // The state lock is held across the registry read above.
        let cacheable = state.registry_flips_open == 0;
        let gen_pred = Self::serving_gen_predicate_core(&reg_rows, state, cacheable);
        let records = self.fetch_all_binary_records(&gen_pred)?;
        state.live_binary_count = records.len() as u32;
        if let Some(ref mut store) = state.array_store {
            store.rebuild_from(&records, Self::generation_stamp_from_rows(&reg_rows))?;
            let rebuilt = store.snapshot();
            let (payloads, keys) = Self::array_to_payloads_keys(&rebuilt);
            state.brute_force_index.build(&payloads, &keys)?;
            state.mih_index.build(&payloads, &keys)?;
        } else {
            let payloads: Vec<VectorPayload> = records
                .iter()
                .map(|(_, bytes)| VectorPayload {
                    kind: VectorKind::Binary,
                    dim: 256,
                    bytes: bytes.clone(),
                    scale: None,
                })
                .collect();
            let keys: Vec<VectorRecordKey> = records.into_iter().map(|(k, _)| k).collect();
            state.brute_force_index.build(&payloads, &keys)?;
            state.mih_index.build(&payloads, &keys)?;
        }
        state.binary_pair_generations = Self::generation_stamp_from_rows(&reg_rows);
        state.deferred_live_keys = None;
        // A build that read the registry while a publish flip was open may
        // hold an uncommitted serving generation. It serves this call, but is
        // not marked built, so the next access rebuilds it from committed state.
        state.index_built = cacheable;
        Self::select_index(state);
        Ok(())
    }

    /// Rebuild the binary resident array from the `vectors` table.
    ///
    /// Used after a generation swap to refresh the in-memory binary lane with
    /// new-serving rows. Delegates to `rebuild_binary_index_from_table_locked`
    /// which handles both the array-store and no-store paths.
    pub(super) fn rebuild_binary_index_from_table(&self) -> Result<(), SynapseKitError> {
        let mut state = self.state.lock()
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        self.rebuild_binary_index_from_table_locked(&mut state)
    }
}
