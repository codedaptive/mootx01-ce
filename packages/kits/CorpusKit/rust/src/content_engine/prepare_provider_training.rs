// prepare_provider_training.rs: `CorpusContentEngine` `prepare_provider_training`.

use super::*;

impl CorpusContentEngine {
    pub(super) fn prepare_provider_training(
        &self,
        job: ProviderTrainingJob,
        all_ids: &[CorpusContentId],
        indexed_states: &BTreeMap<String, CorpusIndexState>,
        now_millis: i64,
        budget: Option<&RetrainingBudget>,
    ) -> CorpusKitResult<(PreparedProviderTraining, RetrainingOutcome)> {
        let slot = &self.slots[job.slot_index];
        let (mut fresh, mut counts_accumulator) = {
            let counts = slot.counts.lock().map_err(|_| {
                CorpusKitError::StoreUnavailable("provider counts mutex poisoned".into())
            })?;
            let state = counts.as_ref().ok_or_else(|| {
                CorpusKitError::NotTrainable(format!(
                    "provider {} has no retained counts accumulator",
                    job.model_id
                ))
            })?;
            (
                state
                    .accumulator
                    .reconstruct_trainable_basis(&job.fresh_basis_blob)?,
                state
                    .accumulator
                    .reconstruct_trainable_basis(&job.fresh_basis_blob)?,
            )
        };

        let mut subsumed_references = Vec::new();
        // Unresolved IDs get non-subsumed sentinels after reference deletion:
        // their content is outside the trained base. Retaining indexed metadata
        // keeps same-digest readmission an idempotent no-op (B-14, S-448).
        let mut skipped_references = Vec::new();
        let mut document_count = 0usize;
        let mut all_texts: Vec<String> = Vec::new();
        if budget.is_some() { all_texts.reserve(all_ids.len()); }
        let mut cursor = 0usize;
        while cursor < all_ids.len() {
            Self::check_retraining_budget(budget)?;
            let end = (cursor + Self::TRAINING_PAGE_SIZE).min(all_ids.len());
            let mut texts = Vec::with_capacity(end - cursor);
            for id in &all_ids[cursor..end] {
                Self::check_retraining_budget(budget)?;
                match self.source.record(id)? {
                    Some(record) => {
                        let indexed = indexed_states.get(&record.id);
                        if indexed.map_or(true, |state| {
                            state.revision != record.revision
                                || state.digest != record.digest
                                || state.index_version != CONTENT_ENGINE_INDEX_VERSION
                        }) {
                            subsumed_references.push(PersistedCountsReference {
                                model_id: job.model_id.clone(),
                                model_version: job.model_version.clone(),
                                content_id: record.id.clone(),
                                revision: record.revision,
                                digest: record.digest.clone(),
                                updated_at_millis: now_millis,
                                flags: PersistedCountsReference::FLAG_SUBSUMED,
                                growth_term_digests: Vec::new(),
                            });
                        }
                        // Training coherence: the basis vocabulary must match the text
                        // that gets projected through it at embed time. Use
                        // effective_dense_text so the basis is trained on the same
                        // representation the float-lane will embed later. For records
                        // with no dense_composition_text this is identical to record.text.
                        texts.push(record.effective_dense_text().to_string());
                    }
                    None => {
                        // The sentinel stays pending because this ID is outside the trained
                        // base. Preserve its last indexed checkpoint, or use 0/"" if absent,
                        // so reference metadata follows B-14 (S-448).
                        eprintln!(
                            "[corpus-content-engine] WARNING: source.record({}) returned nil \
                             during training for model '{}' — content ID skipped; sentinel \
                             reference row will be upserted inside the publication transaction",
                            id, job.model_id
                        );
                        let indexed = indexed_states.get(id);
                        skipped_references.push(PersistedCountsReference {
                            model_id: job.model_id.clone(),
                            model_version: job.model_version.clone(),
                            content_id: id.clone(),
                            revision: indexed.map_or(0, |state| state.revision),
                            digest: indexed.map_or_else(String::new, |state| state.digest.clone()),
                            updated_at_millis: now_millis,
                            flags: 0,
                            growth_term_digests: Vec::new(),
                        });
                    }
                }
            }
            let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
            if budget.is_none() { fresh.accumulate_training(&refs); }
            else { all_texts.extend(texts.iter().cloned()); }
            for text in &texts {
                Self::check_retraining_budget(budget)?;
                counts_accumulator.add_to_counts(text);
            }
            Self::check_retraining_budget(budget)?;
            document_count += texts.len();
            cursor = end;
        }
        let outcome = if let Some(budget) = budget {
            let refs: Vec<&str> = all_texts.iter().map(String::as_str).collect();
            fresh.train_on_corpus_with_budget(&refs, budget)
        } else {
            fresh.finalize_training();
            RetrainingOutcome::Completed
        };

        if let RetrainingOutcome::Skipped(reason) = outcome {
            return Err(CorpusKitError::RetrainingSkipped(reason));
        }
        Self::check_retraining_budget(budget)?;
        let basis_blob = fresh.serialize_basis();
        let basis_digest = crate::content::content_digest_bytes(&basis_blob);
        Ok((PreparedProviderTraining {
            basis_row: PersistedBasis {
                model_id: job.model_id.clone(),
                model_version: job.model_version.clone(),
                basis: basis_blob,
                trained_at_secs: now_millis / 1000,
                trained_chunk_count: document_count,
            },
            counts_row: PersistedCounts {
                model_id: job.model_id.clone(),
                model_version: job.model_version.clone(),
                counts: counts_accumulator.serialize_counts(),
                document_count,
                vocab_size: counts_accumulator.counts_vocabulary_size(),
                updated_at_millis: now_millis,
            },
            job,
            provider: fresh,
            counts_accumulator,
            basis_digest,
            subsumed_references,
            skipped_references,
        }, outcome))
    }
}
