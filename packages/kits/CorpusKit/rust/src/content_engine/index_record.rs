// index_record.rs: `CorpusContentEngine` `reload_counts_from_storage` and `index_record`.

use super::*;

impl CorpusContentEngine {
    pub(super) fn reload_counts_from_storage(&self) -> CorpusKitResult<()> {
        for slot in &self.slots {
            let Some(fresh_blob) = slot.fresh_basis_blob.as_ref() else {
                continue;
            };
            let (model_id, model_version) = {
                let handle = slot.handle.lock().unwrap();
                let provider = handle.provider();
                (
                    provider.model_id().to_string(),
                    provider.model_version().to_string(),
                )
            };
            let persisted = self.counts_store.load(&model_id, &model_version)?;
            let mut counts = slot.counts.lock().unwrap();
            let state = counts.as_ref().ok_or_else(|| {
                CorpusKitError::NotTrainable(format!(
                    "provider {model_id} has no retained counts accumulator"
                ))
            })?;
            let mut accumulator = state.accumulator.reconstruct_trainable_basis(fresh_blob)?;
            let document_count = if let Some(row) = persisted {
                // Prefers term rows, falls back to the legacy blob — the same
                // decision as the open path, kept in the store so the two
                // cannot diverge.
                self.counts_store.restore_counts_into(
                    accumulator.as_mut(),
                    &model_id,
                    &model_version,
                )?;
                row.document_count
            } else {
                0
            };
            let mut growth_term_digests = BTreeSet::new();
            for reference in self.counts_store.references(&model_id, &model_version)? {
                // Already represented by the published base; retained only
                // until the delayed admission commits its checkpoint.
                if reference.is_subsumed() {
                    continue;
                }
                growth_term_digests.extend(reference.growth_term_digests);
            }
            // The STORED anchors are the authority: they were committed in
            // the same transaction as each reference mutation, so a restarted
            // process holds exactly the anchors the live process held. The
            // rebuilt accumulator may legitimately differ in per-term folds
            // for revised identities (it resolves current canonical text);
            // its only behavioral consumer is the next training rebuild,
            // which re-reads the full corpus anyway.
            let (stored_docs, stored_vocab) = self
                .counts_store
                .load(&model_id, &model_version)?
                .map(|row| (row.document_count, row.vocab_size))
                .unwrap_or((
                    document_count,
                    accumulator.counts_vocabulary_size() + growth_term_digests.len(),
                ));
            *counts = Some(crate::corpus::CountsState {
                accumulator,
                document_count: stored_docs,
                vocab_anchor: stored_vocab,
                growth_term_digests,
            });
        }
        Ok(())
    }

    pub(super) fn index_record(
        &self,
        record: &CorpusContentRecord,
        applied_cursor: Option<&str>,
        force: bool,
        now_millis: i64,
        slot_scope: SlotScope,
    ) -> CorpusKitResult<()> {
        if let Some(checkpoint) =
            self.prepare_index_record(record, applied_cursor, force, now_millis, slot_scope, None, None, false)?
        {
            self.commit_direct_index(record, &checkpoint, now_millis)?;
        }
        Ok(())
    }
}
