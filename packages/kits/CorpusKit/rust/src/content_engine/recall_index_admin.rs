// recall_index_admin.rs: `CorpusContentEngine` `destroy_recall_index`, `provider_generation_token` and `validate`.

use super::*;

impl CorpusContentEngine {
    /// Destroy this engine's recall index — OWNERSHIP-SCOPED: exact-key
    /// vector deletes (checkpointed IDs × slots × lanes), wholesale clears
    /// only on corpus-exclusive tables, claim release for the "corpus"
    /// consumer. Tombstones whose vector rows a shared family kept survive the
    /// checkpoint clear, so the next reconcile still deletes those rows.
    pub fn destroy_recall_index(&self) -> CorpusKitResult<()> {
        // Claim-aware: keys in representation families another retained
        // consumer also claims are NOT deleted — that claimant may own the
        // exact same rows. The engine releases its own claims below; the
        // surviving claimant's rows survive with it.
        let shared = self.shared_representation_families()?;
        let ids = self.indexed_content_ids()?;
        let mut keys: Vec<VectorExactKey> = Vec::new();
        for id in &ids {
            for key in self.unit_keys(id)? {
                for slot in &self.slots {
                    for lane in CLAIMED_LANES {
                        if shared.contains(&format!("{}|{lane}", slot.model_id)) {
                            continue;
                        }
                        keys.push(VectorExactKey::new(
                            key.clone(),
                            lane,
                            slot.model_id.clone(),
                        ));
                    }
                }
            }
        }
        self.vector_store
            .delete_vectors(&keys)
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
        self.inverted_index
            .clear_all()
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
        self.index_state.clear_all_except_retained_tombstones()?;
        self.coverage_store.clear_all()?;
        self.basis_store.delete_all()?;
        self.counts_store.delete_all()?;
        self.claims
            .release_all_claims(CLAIMS_CONSUMER)
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
        Ok(())
    }

    pub(super) fn provider_generation_token(&self) -> String {
        let generations = self
            .slots
            .iter()
            .map(|slot| {
                let handle = slot.handle.lock().unwrap();
                let provider = handle.provider();
                format!(
                    "{}@{}={}",
                    provider.model_id(),
                    provider.model_version(),
                    slot.basis_digest.lock().unwrap().as_str()
                )
            })
            .collect::<Vec<_>>()
            .join("|");
        format!("{}|{}", self.configuration_fingerprint(), generations)
    }

    pub(super) fn validate(id: &str) -> CorpusKitResult<()> {
        if id.is_empty() || id.contains(INDEX_UNIT_KEY_SEPARATOR) {
            return Err(CorpusKitError::InvalidConfiguration(
                "content IDs must be non-empty and must not contain the U+001F separator".into(),
            ));
        }
        Ok(())
    }
}
