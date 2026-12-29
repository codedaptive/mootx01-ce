// One function of 155 lines; it stays whole under the small-files conversion's no-logic-change rule.

use super::*;

impl CorpusContentEngine {
    // ── Maintained counts ────────────────────────────────────────────────

    /// Direct-path last-write publication under the same durable-reference
    /// authority as the queue batch. Reference mutation, nondecreasing anchors,
    /// and the corresponding content checkpoint commit together.
    pub(super) fn commit_direct_index(
        &self,
        record: &CorpusContentRecord,
        checkpoint: &CorpusIndexState,
        now_millis: i64,
    ) -> CorpusKitResult<()> {
        let _commit_guard = self
            .counts_commit_lock
            .lock()
            .map_err(|_| CorpusKitError::StoreUnavailable("counts commit lock poisoned".into()))?;
        // A prior failed commit whose reload ALSO failed leaves the in-memory
        // accumulator dirty; heal from storage before any new fold.
        if self.counts_reload_required.load(Ordering::Acquire) {
            self.reload_counts_from_storage()?;
            self.counts_reload_required.store(false, Ordering::Release);
        }
        let mut references: Vec<(PersistedCountsReference, usize, bool, BTreeSet<String>)> =
            Vec::new();
        let mut consumed_subsumed_references: Vec<(String, String, String)> = Vec::new();
        for (slot_index, slot) in self.slots.iter().enumerate() {
            if slot.counts.lock().unwrap().is_none() {
                continue;
            }
            let (model_id, model_version) = {
                let handle = slot.handle.lock().unwrap();
                let p = handle.provider();
                (p.model_id().to_string(), p.model_version().to_string())
            };
            let mut term_digests = BTreeSet::new();
            let counts_document = match self
                .counts_store
                .reference_for(&model_id, &model_version, &record.id)?
            {
                Some(existing) if existing.digest == record.digest => {
                    if existing.is_subsumed() {
                        consumed_subsumed_references.push((
                            model_id.clone(),
                            model_version.clone(),
                            record.id.clone(),
                        ));
                    }
                    continue;
                }
                Some(existing) => {
                    term_digests.extend(existing.growth_term_digests);
                    false
                }
                None => self.index_state.state(&record.id)?.is_none(),
            };
            {
                let counts = slot.counts.lock().unwrap();
                if let Some(state) = counts.as_ref() {
                    for term in default_keyword_tokens(&record.text) {
                        if !state.accumulator.counts_contains_term(&term) {
                            term_digests
                                .insert(crate::content::content_digest_bytes(term.as_bytes()));
                        }
                    }
                }
            }
            references.push((
                PersistedCountsReference {
                    model_id,
                    model_version,
                    content_id: record.id.clone(),
                    revision: record.revision,
                    digest: record.digest.clone(),
                    updated_at_millis: now_millis,
                    flags: 0,
                    growth_term_digests: term_digests.iter().cloned().collect(),
                },
                slot_index,
                counts_document,
                term_digests,
            ));
        }
        // Update the exact identity-scoped growth set first; the transaction
        // persists those same hashes with the resulting anchors.
        let mut anchor_rows: Vec<(String, String, usize, usize)> = Vec::new();
        for (reference, slot_index, counts_document, term_digests) in &references {
            let mut counts = self.slots[*slot_index].counts.lock().unwrap();
            if let Some(state) = counts.as_mut() {
                state
                    .growth_term_digests
                    .extend(term_digests.iter().cloned());
                if *counts_document {
                    state.document_count += 1;
                }
                state.vocab_anchor = state.vocab_anchor.max(
                    state.accumulator.counts_vocabulary_size() + state.growth_term_digests.len(),
                );
                anchor_rows.push((
                    reference.model_id.clone(),
                    reference.model_version.clone(),
                    state.document_count,
                    state.vocab_anchor,
                ));
            }
        }
        let counts_store = &self.counts_store;
        let index_state = &self.index_state;
        let result = self
            .storage
            .transaction(persistence_kit::IsolationLevel::Serializable, &mut |txn| {
                let rows = txn.row_store();
                for (model_id, model_version, content_id) in &consumed_subsumed_references {
                    counts_store
                        .delete_reference_into(model_id, model_version, content_id, &rows)
                        .map_err(|error| persistence_kit::StorageError::BackendError {
                            underlying: format!("direct subsumed reference: {error:?}"),
                        })?;
                }
                for (reference, _, _, _) in &references {
                    counts_store
                        .upsert_reference_into(reference, &rows)
                        .map_err(|error| persistence_kit::StorageError::BackendError {
                            underlying: format!("direct counts reference: {error:?}"),
                        })?;
                }
                for (model_id, model_version, document_count, vocab_anchor) in &anchor_rows {
                    counts_store
                        .update_anchors_into(
                            model_id,
                            model_version,
                            *document_count,
                            *vocab_anchor,
                            &rows,
                        )
                        .map_err(|error| persistence_kit::StorageError::BackendError {
                            underlying: format!("direct counts anchors: {error:?}"),
                        })?;
                }
                index_state.advance_into(checkpoint, &rows).map_err(|error| {
                    persistence_kit::StorageError::BackendError {
                        underlying: format!("direct checkpoint: {error:?}"),
                    }
                })?;
                Ok(())
            })
            .map_err(|error| CorpusKitError::StoreUnavailable(format!("{error:?}")));
        if let Err(transaction_error) = result {
            self.counts_reload_required.store(true, Ordering::Release);
            if let Err(reload_error) = self.reload_counts_from_storage() {
                return Err(CorpusKitError::StoreUnavailable(format!(
                    "{transaction_error:?}; reload durable counts: {reload_error:?}"
                )));
            }
            self.counts_reload_required.store(false, Ordering::Release);
            return Err(transaction_error);
        }
        Ok(())
    }
}
