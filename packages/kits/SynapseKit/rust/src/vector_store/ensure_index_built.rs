//! `VectorStore`: building the binary indexes on first use.

use super::*;

impl VectorStore {
    // -----------------------------------------------------------------------
    // Resident index lifecycle (visible to the parent module)
    // -----------------------------------------------------------------------

    /// Ensure both indexes are populated. Idempotent — no-op once built.
    ///
    /// Must be called with the state mutex already locked.
    ///
    /// After building, `live_binary_count` is set from the loaded array and
    /// `select_index` is called to initialise the threshold routing.
    ///
    /// Build strategy (in priority order):
    ///   1. Sidecar present, its generation stamp equals the registry's, and
    ///      `sidecar_count_matches` accepts its live count (a COUNT of serving
    ///      binary rows equal to it, or, when the COUNT exceeds it, that many
    ///      decodable rows): load from sidecar (one OS read, amortised).
    ///   2. Otherwise: fetch all serving binary rows once from the table (source
    ///      of truth), build the resident array, rewrite the sidecar if present.
    pub(super) fn ensure_index_built_locked(
        &self,
        state: &mut HotState,
    ) -> Result<(), SynapseKitError> {
        if state.index_built {
            return Ok(());
        }

        // Build the generation predicate from the durable vector_generations registry.
        // We cannot call serving_gen_predicate() here because it acquires the state
        // mutex, which is already held by our caller (deadlock). Instead we query the
        // registry table directly (no mutex needed) and call serving_gen_predicate_core,
        // which builds the predicate AND refreshes state.serving_generations from the
        // authoritative DB values. This is correct on a fresh reopen where the cache is
        // empty: the durable registry always holds the committed serving generation.
        // Both sidecar_count_matches and fetch_all_binary_records must use the SAME predicate
        // so the sidecar-freshness comparison is consistent.
        let reg_rows = self
            .storage
            .row_store()
            .query("vector_generations", Some(&StoragePredicate::IsTrue), &[], None, None)
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        // The state lock is held across the registry read above.
        let cacheable = state.registry_flips_open == 0;
        let gen_pred = Self::serving_gen_predicate_core(&reg_rows, state, cacheable);
        let current_stamp = Self::generation_stamp_from_rows(&reg_rows);

        if let Some(ref mut store) = state.array_store {
            // Attempt to load from the on-disk sidecar.
            let _ = store.load(); // non-fatal: empty start on failure

            let snap = store.snapshot();

            // Two checks, both required. (1) Generation: the header stamp
            // must equal the registry read above; a sidecar left behind by
            // a crash between the registry flip of publish_shadow_generation
            // and its sidecar rebuild carries the previous stamp and is
            // rejected even when the two generations hold the same number
            // of rows (a full reindex commonly does). It runs first, so a
            // stamp mismatch skips the table count. (2) Compare
            // live-vs-live: snap.live_count() is the number of
            // non-tombstoned slots in the sidecar (written to the header
            // at flush time and recomputed here from the bitmap).
            // sidecar_count_matches compares it with the serving binary rows
            // of the `vectors` table, so superseded rows pending reclaim do
            // not count. A COUNT at or below the live count decides without
            // reading a row; only a larger one counts the decodable rows.
            // Passing snap.count instead would include tombstoned slots and
            // trigger a rebuild after every delete.
            if store.generation_stamp() == &current_stamp
                && self.sidecar_count_matches(&gen_pred, snap.live_count())?
            {
                // Sidecar and table agree on generation and live records — use the sidecar.
                state.live_binary_count = snap.live_count() as u32;
                let (payloads, keys) = Self::array_to_payloads_keys(&snap);
                state.brute_force_index.build(&payloads, &keys)?;
                state.mih_index.build(&payloads, &keys)?;
            } else {
                // Stale sidecar: rebuild from the table (serving generation only)
                // under the registry stamp the rows were fetched with.
                state.sidecar_rebuild_count += 1;
                let records = self.fetch_all_binary_records(&gen_pred)?;
                state.live_binary_count = records.len() as u32;
                let store_ref = state.array_store.as_mut().unwrap();
                store_ref.rebuild_from(&records, current_stamp.clone())?;
                let rebuilt = store_ref.snapshot();
                let (payloads, keys) = Self::array_to_payloads_keys(&rebuilt);
                state.brute_force_index.build(&payloads, &keys)?;
                state.mih_index.build(&payloads, &keys)?;
            }
        } else {
            // No sidecar: build the array in memory from the table (serving gen only).
            let records = self.fetch_all_binary_records(&gen_pred)?;
            state.live_binary_count = records.len() as u32;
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

        state.binary_pair_generations = current_stamp;
        state.deferred_live_keys = None;
        // A build that read the registry while a publish flip was open may
        // hold an uncommitted serving generation. It serves this call, but is
        // not marked built, so the next access rebuilds it from committed state.
        state.index_built = cacheable;
        Self::select_index(state);
        Ok(())
    }
}
