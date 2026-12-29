// One function of 209 lines; it stays whole under the small-files conversion's no-logic-change rule.

use super::*;

impl CorpusContentEngine {
    /// Last-write transaction for a durable queue batch. A crash can observe
    /// either the old counts/checkpoints (and replay the durable references) or
    /// the new pair, never a checkpoint that outruns its maintained counts.
    pub(crate) fn commit_queue_batch(
        &self,
        checkpoints: &[CorpusIndexState],
        counts_updates: &[(String, i64, String, String)],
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
        // The published provider counts stay frozen. Each reference carries
        // only the hashes of genuinely novel terms accumulated for that
        // identity, making repeated revisions byte-identical across reopen.
        let mut references: Vec<(PersistedCountsReference, usize, BTreeSet<String>, bool)> =
            Vec::new();
        let mut consumed_subsumed_references: Vec<(String, String, String)> = Vec::new();
        if !counts_updates.is_empty() {
            // Deduplicate content IDs once before the slot loop so the batch
            // query (one per slot) fetches exactly the set needed.
            let mut seen_ids = HashSet::new();
            let unique_content_ids: Vec<&str> = counts_updates
                .iter()
                .filter_map(|(cid, _, _, _)| {
                    if seen_ids.insert(cid.as_str()) {
                        Some(cid.as_str())
                    } else {
                        None
                    }
                })
                .collect();
            for (slot_index, slot) in self.slots.iter().enumerate() {
                let (model_id, model_version) = {
                    let handle = slot.handle.lock().unwrap();
                    let provider = handle.provider();
                    (
                        provider.model_id().to_string(),
                        provider.model_version().to_string(),
                    )
                };
                if slot.counts.lock().unwrap().is_none() {
                    continue;
                }
                // Batch-fetch all references for this slot in one WHERE…IN query. An absent
                // reference is None in the map.
                let existing_refs = self.counts_store.references_for(
                    &model_id,
                    &model_version,
                    &unique_content_ids,
                )?;
                let mut admitted_ids = HashSet::new();
                for (content_id, revision, digest, text) in counts_updates {
                    if !admitted_ids.insert(content_id.clone()) {
                        continue;
                    }
                    let mut term_digests = BTreeSet::new();
                    let counts_document = match existing_refs.get(content_id.as_str()) {
                        Some(existing) if existing.digest == *digest => {
                            if existing.is_subsumed() {
                                consumed_subsumed_references.push((
                                    model_id.clone(),
                                    model_version.clone(),
                                    content_id.clone(),
                                ));
                            }
                            continue;
                        }
                        Some(existing) => {
                            term_digests.extend(existing.growth_term_digests.iter().cloned());
                            false
                        }
                        None => self.index_state.state(content_id)?.is_none(),
                    };
                    {
                        let counts = slot.counts.lock().unwrap();
                        if let Some(state) = counts.as_ref() {
                            for term in default_keyword_tokens(text) {
                                if !state.accumulator.counts_contains_term(&term) {
                                    term_digests.insert(crate::content::content_digest_bytes(
                                        term.as_bytes(),
                                    ));
                                }
                            }
                        }
                    }
                    references.push((
                        PersistedCountsReference {
                            model_id: model_id.clone(),
                            model_version: model_version.clone(),
                            content_id: content_id.clone(),
                            revision: *revision,
                            digest: digest.clone(),
                            updated_at_millis: now_millis,
                            flags: 0,
                            growth_term_digests: term_digests.iter().cloned().collect(),
                        },
                        slot_index,
                        term_digests,
                        counts_document,
                    ));
                }
            }
        }
        // Advance compact growth contributions before the durable commit; the
        // same hashes are written with the anchors, so reload is exact.
        let mut touched_slots: BTreeSet<usize> = BTreeSet::new();
        for (_, slot_index, term_digests, counts_document) in &references {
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
                touched_slots.insert(*slot_index);
            }
        }
        let mut anchor_rows: Vec<(String, String, usize, usize)> = Vec::new();
        for slot_index in &touched_slots {
            let slot = &self.slots[*slot_index];
            let (model_id, model_version) = {
                let handle = slot.handle.lock().unwrap();
                let provider = handle.provider();
                (
                    provider.model_id().to_string(),
                    provider.model_version().to_string(),
                )
            };
            let counts = slot.counts.lock().unwrap();
            if let Some(state) = counts.as_ref() {
                anchor_rows.push((
                    model_id,
                    model_version,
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
                            underlying: format!("queue subsumed reference: {error:?}"),
                        })?;
                }
                for (reference, _, _, _) in &references {
                    counts_store
                        .upsert_reference_into(reference, &rows)
                        .map_err(|error| persistence_kit::StorageError::BackendError {
                            underlying: format!("queue counts reference: {error:?}"),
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
                            underlying: format!("queue counts anchors: {error:?}"),
                        })?;
                }
                for checkpoint in checkpoints {
                    index_state
                        .advance_into(checkpoint, &rows)
                        .map_err(|error| persistence_kit::StorageError::BackendError {
                            underlying: format!("queue checkpoint: {error:?}"),
                        })?;
                }
                Ok(())
            })
            .map_err(|error| CorpusKitError::StoreUnavailable(format!("{error:?}")));
        if let Err(transaction_error) = result {
            // The storage transaction is the authority even if a backend
            // reports an ambiguous commit error. Reload only on this rare
            // path; retaining rollback copies during every successful burst
            // would duplicate the estate-scale counts blobs in memory.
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
