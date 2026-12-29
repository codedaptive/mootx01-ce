// derived_state.rs: `CorpusContentEngine` `delete_derived_rows`, `derived_vector_keys`, `shared_representation_families` and `clear_derived_state`.

use super::*;

impl CorpusContentEngine {
    /// Delete BM25 postings and vector rows for the given unit keys —
    /// exact-key scoped, never model-wide. `shared` is the caller's
    /// `shared_representation_families()`, computed once per operation.
    /// CLAIM-AWARE derived-row delete: a key whose (model, lane)
    /// representation family is also claimed by another retained consumer
    /// is NOT deleted — the row may serve that claimant's exact
    /// representation. The engine only removes what it exclusively owns.
    pub(super) fn delete_derived_rows(
        &self,
        unit_keys: &BTreeSet<String>,
        shared: &HashSet<String>,
    ) -> CorpusKitResult<()> {
        for key in unit_keys {
            self.inverted_index
                .remove(key)
                .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
        }
        let vector_keys = self.derived_vector_keys(unit_keys, shared);
        self.vector_store
            .delete_vectors(&vector_keys)
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
        Ok(())
    }

    /// The exact vector keys of `unit_keys` at every slot's model and every
    /// claimed lane, skipping the families in `shared`. The keys carry no
    /// generation, so `delete_vectors` removes every generation stored at each
    /// position. `pub(super)` because `release_retained_shared_rows.rs` calls it.
    pub(super) fn derived_vector_keys(
        &self,
        unit_keys: &BTreeSet<String>,
        shared: &HashSet<String>,
    ) -> Vec<VectorExactKey> {
        let mut keys = Vec::new();
        for key in unit_keys {
            for slot in &self.slots {
                for lane in CLAIMED_LANES {
                    if shared.contains(&format!("{}|{lane}", slot.model_id)) {
                        continue;
                    }
                    keys.push(VectorExactKey::new(key.clone(), lane, slot.model_id.clone()));
                }
            }
        }
        keys
    }

    /// Representation families (model_id|lane) this engine's slots write
    /// that at least one OTHER consumer also claims. Rows in these
    /// families are never deleted by the engine's remove/destroy paths.
    pub(super) fn shared_representation_families(&self) -> CorpusKitResult<std::collections::HashSet<String>> {
        let mut out = std::collections::HashSet::new();
        for slot in &self.slots {
            let (model_id, model_version) = {
                let handle = slot.handle.lock().unwrap();
                let p = handle.provider();
                (p.model_id().to_string(), p.model_version().to_string())
            };
            for lane in CLAIMED_LANES {
                let claimants = self
                    .claims
                    .claimants(&VectorRepresentationKey::new(
                        model_id.clone(),
                        model_version.clone(),
                        lane,
                    ))
                    .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
                if claimants.iter().any(|c| c != CLAIMS_CONSUMER) {
                    out.insert(format!("{model_id}|{lane}"));
                }
            }
        }
        Ok(out)
    }

    /// Soft-delete derived state for `id` (the remove path). Clears BM25
    /// postings, the vector rows the engine exclusively owns, and coverage
    /// rows; retains the `corpus_index_state` row as a tombstone with
    /// `removed=1`. The tombstone ensures the idempotence gate distinguishes
    /// removed content from never-indexed content, and re-ingest fires
    /// naturally when the content is re-introduced. Rows in a family another
    /// consumer claims are kept, and the tombstone then also sets the
    /// shared-rows bit so the release sweep owes their delete.
    pub(super) fn clear_derived_state(&self, id: &str, now_millis: i64) -> CorpusKitResult<()> {
        let keys = self.unit_keys(id)?;
        // Computed once: it decides which vector rows the delete keeps and
        // whether the tombstone owes a release sweep.
        let shared = self.shared_representation_families()?;
        self.delete_derived_rows(&keys, &shared)?;
        self.coverage_store.clear(id)?;
        #[cfg(feature = "standalone-passages")]
        if matches!(
            self.configuration.index_unit(),
            CorpusIndexUnitPolicy::TokenWindows { .. }
        ) {
            self.storage
                .row_store()
                .delete(
                    "corpus_passages",
                    &StoragePredicate::Eq(
                        Column::new("corpus_passages", "content_id"),
                        TypedValue::Text(id.to_string()),
                    ),
                )
                .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
        }
        // Soft-remove: retain the checkpoint row as a tombstone with removed=1
        // rather than hard-deleting it. This distinguishes removed content from
        // never-indexed content and allows re-ingest to fire naturally. When a
        // family was kept for another consumer, the tombstone also records that
        // the release sweep still owes this id's rows.
        self.index_state
            .soft_remove(id, now_millis, !shared.is_empty())?;
        Ok(())
    }
}
