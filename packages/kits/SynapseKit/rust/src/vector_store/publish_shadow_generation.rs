// Over 150 lines: one function with its doc comment (publish_shadow_generation, 151 lines); splitting it would change logic.
//! `VectorStore`: publishing a shadow generation.

use super::*;

impl VectorStore {
    /// Atomically publish the shadow generation for the given model IDs.
    ///
    /// ONE storage transaction flips serving_generation = shadow_generation and
    /// clears shadow_generation / sets shadow_state = 'pending-reclaim' for named
    /// models with a building shadow; other models are skipped. A reader sees
    /// the old generation set or the new set, never a mixture. If the transaction
    /// does not commit, the old generation continues
    /// to serve (crash-mid-publish safe).
    ///
    /// After the flip commits: drops resident float/HNSW indices for the swapped
    /// models, deletes retired hnsw_graph rows, rebuilds the binary resident
    /// array from new serving rows, and rebuilds the HNSW graph for each model
    /// (each rebuild attempt stamps and persists the graph with the new
    /// serving generation before returning). A crash between flip-commit and
    /// rebuild leaves a generation-mismatched graph → treated as absent.
    ///
    /// A rebuild attempt the install guard abandons, because a serving write,
    /// delete or invalidation of the model or another publish flip landed
    /// between its table read and its install, is retried: three attempts in
    /// all, each taking a fresh flip epoch and membership stamp before its
    /// table read (SPEC B-13h). When all three abandon, the swap itself
    /// installs and persists no graph for the model, the exact index answers
    /// its queries, and a later standalone `rebuild_hnsw_index` or the model's
    /// next swap may still build one. The retry runs here, at swap time; the
    /// query path never rebuilds.
    pub fn publish_shadow_generation(&self, model_ids: &[&str]) -> Result<(), SynapseKitError> {
        if model_ids.is_empty() {
            return Ok(());
        }

        let _permit = self.admission.ordinary()?;
        self.ensure_commit_observer()?;
        let _mutation = self.begin_durable_mutation()?;
        // Collect shadow generation for each model before the flip.
        let mut shadow_by_model: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
        for &model_id in model_ids {
            let sg = {
                let state = self.state.lock()
                    .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
                state.shadow_generations.get(model_id).copied()
            };
            let sg = match sg {
                Some(v) => v,
                None => {
                    // Not cached — query the registry.
                    match self.shadow_generation(model_id)? {
                        Some(v) => v,
                        None => continue, // No active shadow — skip.
                    }
                }
            };
            shadow_by_model.insert(model_id.to_string(), sg);
        }
        if shadow_by_model.is_empty() {
            return Ok(());
        }

        // ONE atomic transaction: serving_gen = shadow_gen, shadow_gen = NULL,
        // shadow_state = 'pending-reclaim'. The flip commits for every model or
        // for none. A reader on another connection sees the old generation until
        // the commit; a reader on this store's SQLite connection can see the
        // uncommitted flip, so while the block is open registry reads are not
        // cached (see `registry_flips_open`) and a rollback leaves no cached
        // trace of the flip.
        let flip_window = RegistryFlipWindow::open(&self.state)?;
        let flipped = with_transaction(
            self.storage.as_ref(),
            IsolationLevel::Serializable,
            |txn| {
                let row_store = txn.row_store();
                for (model_id, shadow_gen) in &shadow_by_model {
                    let mut values = std::collections::BTreeMap::new();
                    values.insert("model_id".to_string(), TypedValue::Text(model_id.clone()));
                    values.insert("serving_generation".to_string(), TypedValue::Int(*shadow_gen));
                    values.insert("shadow_generation".to_string(), TypedValue::Null);
                    values.insert("shadow_state".to_string(), TypedValue::Text("pending-reclaim".to_string()));
                    row_store
                        .upsert("vector_generations", values, &["model_id".to_string()])
                        .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
                }
                Ok(())
            },
            |e| SynapseKitError::StoreUnavailable(e.to_string()),
        );
        // Close the flip window whatever the outcome. A panic inside the block
        // closes it too, when the unwind drops the window.
        drop(flip_window);
        flipped?;

        // Flip committed. Update in-memory generation caches.
        {
            let mut state = self.state.lock()
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            for (model_id, shadow_gen) in &shadow_by_model {
                state.serving_generations.insert(model_id.clone(), *shadow_gen);
                state.shadow_generations.remove(model_id);
                state.shadow_states.insert(model_id.clone(), "pending-reclaim".to_string());
                // Drop stale float and HNSW indices — they were built on the old
                // serving generation. A crash here leaves the maps empty, which is safe:
                // the query path falls back to load_hnsw_graph_if_present / table scan.
                // The membership bump makes a load that read the old
                // generation abandon its install (SPEC B-13h install guard).
                Self::bump_hnsw_membership(&mut state, model_id);
                state.float_indices.remove(model_id);
                state.hnsw_indices.remove(model_id);
            }
        }

        // Delete hnsw_graph rows of retired generations (all ≠ new serving gen).
        // Safe to run outside the flip transaction: the generation mismatch check
        // in load_hnsw_graph_if_present already treats stale rows as absent.
        let row_store = self.storage.row_store();
        for (model_id, new_serving_gen) in &shadow_by_model {
            row_store
                .delete(
                    "hnsw_graph",
                    &StoragePredicate::all(vec![
                        StoragePredicate::Eq(
                            Column::new("hnsw_graph", "model_id"),
                            TypedValue::Text(model_id.clone()),
                        ),
                        StoragePredicate::Not(Box::new(StoragePredicate::Eq(
                            Column::new("hnsw_graph", "generation"),
                            TypedValue::Int(*new_serving_gen),
                        ))),
                    ]),
                )
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        }

        // Rebuild binary resident array from the new serving rows (all models).
        // This replaces the entire resident array so the binary lane serves the
        // new generation.
        self.rebuild_binary_index_from_table()?;

        // Rebuild HNSW graph for each swapped model from new serving float rows.
        // Each attempt stamps the graph with the current serving generation
        // (now shadow_gen) before persisting — the serving_generation cache was
        // updated above, so serving_generation returns the new value. The
        // first attempt that applies its read ends the model's loop; an
        // abandoned attempt is retried, up to SWAP_HNSW_REBUILD_ATTEMPTS in all.
        let swapped: Vec<&str> = shadow_by_model.keys().map(|s| s.as_str()).collect();
        for model_id in swapped {
            for _ in 0..SWAP_HNSW_REBUILD_ATTEMPTS {
                if self.rebuild_hnsw_index_attempt(model_id)? == HnswRebuildOutcome::Applied {
                    break;
                }
            }
        }

        Ok(())
    }
}
