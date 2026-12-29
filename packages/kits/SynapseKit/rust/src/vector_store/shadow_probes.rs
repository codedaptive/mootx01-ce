//! `VectorStore`: shadow-generation probes.

use super::*;

impl VectorStore {
    /// Measured peak shadow payload bytes for the most recent (or current)
    /// shadow build for `model_id`. Returns 0 if no shadow has been started.
    ///
    /// The value sums committed shadow writes, including replacements. Caller
    /// transaction writes count only on their commit notifications, never staging;
    /// replay and resident recovery do not add bytes. A new begin resets the
    /// counter and an explicit abandon clears it, while publication retains it.
    pub fn peak_shadow_storage_bytes(&self, model_id: &str) -> i64 {
        self.state.lock()
            .map(|mut state| {
                Self::collect_commit_notifications(&mut state);
                state.shadow_payload_bytes.get(model_id).copied().unwrap_or(0)
            })
            .unwrap_or(0)
    }

    /// The generation of the HNSW graph instance that last answered a float
    /// nearest-neighbour query for `model_id`. Returns `None` if no float query
    /// has been served since this `VectorStore` was opened.
    ///
    /// Used after publish + query to assert the swap promoted the
    /// graph to the new serving generation before the query was answered.
    pub fn last_served_graph_generation(&self, model_id: &str) -> Option<i64> {
        self.state.lock()
            .ok()
            .and_then(|s| s.last_served_graph_gen.get(model_id).copied())
    }

    /// Every model whose registry row records a 'building' shadow, mapped to
    /// that shadow generation. Read from the `vector_generations` table, not
    /// from the in-memory caches, so a build begun by a process that has since
    /// stopped is listed after a reopen.
    ///
    /// A building shadow stays active until `publish_shadow_generation` or
    /// `abandon_shadow_generation` ends it; `reclaim_superseded_generations`
    /// never deletes it. The re-embed job that owns a build (CorpusKit's
    /// CorpusContentEngine reindex and the rust-providers LSA and topic
    /// providers) is responsible for calling this on start and for resuming
    /// each unfinished build (writes keep routing into the shadow, and publish
    /// promotes it) or abandoning it. No owner calls it today. Until one does,
    /// a building shadow left by a stopped process stays active and writes for
    /// that model route into it; the owner's next `begin_shadow_generation`
    /// ends it by deleting those rows, and the re-embed restores the content.
    pub fn building_shadow_generations(
        &self,
    ) -> Result<std::collections::HashMap<String, i64>, SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        let rows = self
            .storage
            .row_store()
            .query(
                "vector_generations",
                Some(&StoragePredicate::Eq(
                    Column::new("vector_generations", "shadow_state"),
                    TypedValue::Text("building".to_string()),
                )),
                &[],
                None,
                None,
            )
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        let mut building = std::collections::HashMap::new();
        for row in &rows {
            if let (Some(TypedValue::Text(model_id)), Some(TypedValue::Int(sg))) =
                (row.get("model_id"), row.get("shadow_generation"))
            {
                building.insert(model_id.clone(), *sg);
            }
        }
        Ok(building)
    }
}
