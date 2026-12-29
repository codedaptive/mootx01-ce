use super::*;
use crate::provider_train_duty::CorpusProviderTrainDuty;

impl CorpusContentEngine {
    /// Release retired providers and queue any change. This never writes the provider
    /// attestation: the provider-train duty writes it when its work commits, as reindex does.
    pub fn reconcile_configured_providers(&self, now_millis: i64) -> CorpusKitResult<()> {
        // I-25 is independent of provider changes: a foreign consumer may
        // release a tombstone's last claim without changing our generation.
        self.release_retained_shared_rows()?;
        let existing: BTreeSet<_> = self.claims.claims(CLAIMS_CONSUMER)
            .map_err(|error| CorpusKitError::StoreUnavailable(format!("{error:?}")))?
            .into_iter().collect();
        let slot_providers = self.slot_providers();
        let desired = self.desired_claims(&slot_providers, &existing)?;
        let token = self.provider_generation_token();
        if self.provider_configuration_store.generation_token()?.as_ref() == Some(&token) && existing == desired {
            return Ok(());
        }
        let retired = self.release_retired_claims(existing.difference(&desired))?;
        self.delete_retired_providers(slot_providers, retired)?;
        CorpusProviderTrainDuty::mount(&self.storage)?.enqueue(&token, now_millis)
    }

    fn release_retired_claims<'a>(
        &self, stale: impl Iterator<Item = &'a VectorRepresentationKey>,
    ) -> CorpusKitResult<BTreeSet<(String, String)>> {
        let mut retired = BTreeSet::new();
        for key in stale {
            if key.model_id == "lsa-v1" || ["lsa-v1/", "ppmi-v1/", "nmf-v1/"].iter().any(|p| key.model_id.starts_with(p)) { continue; }
            let shared = self.claims.claimants(key)
                .map_err(|error| CorpusKitError::StoreUnavailable(format!("{error:?}")))?
                .into_iter().any(|consumer| consumer != CLAIMS_CONSUMER);
            self.claims.release_claim(CLAIMS_CONSUMER, key)
                .map_err(|error| CorpusKitError::StoreUnavailable(format!("{error:?}")))?;
            if !shared {
                let exact: Vec<_> = self
                    .vector_store
                    .vector_keys(
                        &key.model_id,
                        key.vector_index,
                        &key.model_version,
                        self.storage.row_store().as_ref(),
                    )
                    .map_err(|error| CorpusKitError::StoreUnavailable(format!("{error:?}")))?
                    .into_iter()
                    .collect();
                self.vector_store
                    .delete_vectors(&exact)
                    .map_err(|error| CorpusKitError::StoreUnavailable(format!("{error:?}")))?;
            }
            retired.insert((key.model_id.clone(), key.model_version.clone()));
        }
        Ok(retired)
    }

    fn delete_retired_providers(
        &self, slot_providers: Vec<(String, String)>, mut retired: BTreeSet<(String, String)>,
    ) -> CorpusKitResult<()> {
        // Also find generations left without claims by an interrupted cleanup.
        let desired_providers: BTreeSet<_> = slot_providers.iter().cloned().collect();
        for table in ["corpus_provider_basis", "corpus_provider_counts"] {
            let persisted = self
                .storage
                .row_store()
                .query_projected(table, &["model_id", "model_version"], None, &[], None, None)
                .map_err(|error| CorpusKitError::StoreUnavailable(format!("{error:?}")))?;
            for row in &persisted {
                if let (Some(TypedValue::Text(model_id)), Some(TypedValue::Text(model_version))) =
                    (row.get("model_id"), row.get("model_version"))
                {
                    if model_id == "lsa-v1" || ["lsa-v1/", "ppmi-v1/", "nmf-v1/"].iter().any(|p| model_id.starts_with(p)) { continue; }
                    let key = (model_id.clone(), model_version.clone());
                    if !desired_providers.contains(&key) {
                        retired.insert(key);
                    }
                }
            }
        }

        let desired_model_ids: BTreeSet<String> =
            slot_providers.into_iter().map(|(model_id, _)| model_id).collect();
        for (model_id, model_version) in retired {
            for table in [
                "corpus_provider_basis_meta",
                "corpus_provider_basis",
                "corpus_provider_counts",
                "corpus_provider_count_references",
            ] {
                self.storage
                    .row_store()
                    .delete(
                        table,
                        &StoragePredicate::all(vec![
                            StoragePredicate::Eq(
                                Column::new(table, "model_id"),
                                TypedValue::Text(model_id.clone()),
                            ),
                            StoragePredicate::Eq(
                                Column::new(table, "model_version"),
                                TypedValue::Text(model_version.clone()),
                            ),
                        ]),
                    )
                    .map_err(|error| CorpusKitError::StoreUnavailable(format!("{error:?}")))?;
            }
            if !desired_model_ids.contains(&model_id) {
                self.storage
                    .row_store()
                    .delete(
                        "corpus_provider_coverage",
                        &StoragePredicate::Eq(
                            Column::new("corpus_provider_coverage", "model_id"),
                            TypedValue::Text(model_id),
                        ),
                    )
                    .map_err(|error| CorpusKitError::StoreUnavailable(format!("{error:?}")))?;
            }
        }

        Ok(())
    }
}
