//! `VectorStore`: reclaiming superseded generations.

use super::*;

impl VectorStore {
    /// Idempotent, resumable, batched reclaim of superseded generation rows.
    ///
    /// Deletes `vectors` and `hnsw_graph` rows whose generation is neither the
    /// model's serving_generation nor its 'building' shadow generation, then
    /// clears shadow_state 'pending-reclaim' from the registry.
    ///
    /// A shadow the registry records as 'building' is active whichever process
    /// began it, so a build left by a process that stopped survives a reopen:
    /// its rows are never deleted here and writes keep routing into it.
    /// It ends only by `publish_shadow_generation` or `abandon_shadow_generation`,
    /// called by the re-embed job that owns the build; that job finds it with
    /// `building_shadow_generations`. The rows of an abandoned shadow are deleted
    /// by `abandon_shadow_generation` itself. Reclaim leaves its 'abandoned'
    /// registry row and shadow_generation intact so begin never reissues the number.
    ///
    /// Each model is reclaimed in one storage transaction that reads the
    /// model's registry row and deletes against the keep-set it records, so a
    /// `begin_shadow_generation` that lands during the pass keeps its shadow
    /// rows and its 'building' state.
    ///
    /// Killing mid-reclaim and re-running finishes without error and changes no
    /// query result (serving_generation is already the committed value before
    /// this call). Returns a per-model count of deleted `vectors` rows.
    ///
    ///
    /// `batch_limit: None` — unbounded pass; deletes all superseded rows for each
    /// model and clears the 'pending-reclaim' registry state. Production BETA path.
    ///
    /// `batch_limit: Some(n)` — bounded pass; deletes at most `n` superseded rows
    /// per model using a SELECT-then-DELETE WHERE IN pattern (SQLite's
    /// DELETE…LIMIT requires `SQLITE_ENABLE_UPDATE_DELETE_LIMIT`, which is absent
    /// in PersistenceKit-bundled SQLite). When bounded, the registry state is NOT
    /// cleared — the operation is explicitly partial so a second unbounded pass
    /// can finish the job.
    pub fn reclaim_superseded_generations(
        &self,
        batch_limit: Option<usize>,
    ) -> Result<std::collections::HashMap<String, usize>, SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        let _mutation = self.begin_durable_mutation()?;
        // List the registry to find the models to reclaim. The listing only
        // names them: each model's keep-set is read again inside the
        // transaction that deletes its rows (`reclaim_model`).
        let reg_rows = self.storage.row_store()
            .query(
                "vector_generations",
                Some(&StoragePredicate::IsTrue),
                &[],
                None,
                None,
            )
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;

        let mut summary: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for row in &reg_rows {
            let model_id = match row.get("model_id") {
                Some(TypedValue::Text(s)) => s.clone(),
                _ => continue,
            };
            // One transaction per model: the registry read that fixes the
            // keep-set and every delete it drives run in one block. A
            // begin_shadow_generation that lands while the block is open waits
            // for it to end (its registry write cannot join the block), so its
            // shadow either committed before the read, and is kept, or its rows
            // are written after the deletes. A begin that landed after the
            // listing above is therefore never reclaimed as superseded.
            let mut outcome = (0usize, false);
            with_transaction(
                self.storage.as_ref(),
                IsolationLevel::Serializable,
                |txn| {
                    outcome = Self::reclaim_model(&model_id, batch_limit, txn.row_store().as_ref())?;
                    Ok(())
                },
                |e| SynapseKitError::StoreUnavailable(e.to_string()),
            )?;
            let (deleted, cleared_pending_reclaim) = outcome;
            if cleared_pending_reclaim {
                // When this pass clears the registry's 'pending-reclaim' state, drop the
                // cached copy too, but only if the cache still holds it: a begin that
                // ran since the block committed has cached 'building', which stays.
                if let Ok(mut state) = self.state.lock() {
                    if state.shadow_states.get(&model_id).map(String::as_str) == Some("pending-reclaim") {
                        state.shadow_states.remove(&model_id);
                    }
                }
            }
            if deleted > 0 {
                summary.insert(model_id, deleted);
            }
        }
        Ok(summary)
    }
}
