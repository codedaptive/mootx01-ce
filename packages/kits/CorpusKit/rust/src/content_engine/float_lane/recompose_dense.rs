// recompose_dense.rs: `recompose_dense_vector`, which rewrites only the dense
// float row of one content record.

use super::*;

impl CorpusContentEngine {
    /// Re-embed ONLY the dense float vector for a single content ID.
    ///
    /// Resolves the current record from the source — picking up any newly-written
    /// `dense_composition_text` (e.g. a distillate written by the GLK drain rider)
    /// — and writes a fresh float-vector row (vector_index: 1) for each active slot
    /// whose lane-1 key is in the desired claim set (`CLAIMED_LANES`), computed
    /// without registering anything. Only the float lane is updated: BM25, binary
    /// (Hamming) vectors, claims, coverage, and the idempotence checkpoint are
    /// NOT touched.
    ///
    /// **Why not the full index path?** The idempotence gate keys on the CONTENT
    /// digest (unchanged by distillation). Calling `index_record(force: true)`
    /// would bypass the gate but also re-run BM25 indexing, disturbing IDF state.
    /// This method targets only the float lane, preserving BM25 isolation:
    /// BM25 scores are byte-identical before/after.
    ///
    /// Routes through the CCE, not directly to `VectorStore`, so counts-admission
    /// serialization holds. Returns `false` only when the ID no longer resolves.
    ///
    /// The rewritten row is filed at the record's own `filed_at_millis`. The
    /// method takes no caller instant: no write it makes is about the write
    /// itself, so nothing would carry one.
    pub fn recompose_dense_vector(&self, id: &str) -> CorpusKitResult<bool> {
        Self::validate(id)?;
        match self.source.record(id)? {
            Some(record) => {
                self.recompose_dense_float(&record)?;
                Ok(true)
            }
            None => Ok(false),
        }
    }

    /// Dense-float-only vector upsert for one content record. Writes the float
    /// (vector_index: 1) row, using `effective_dense_text`, for each slot whose
    /// lane-1 key the desired claim set holds. Does NOT touch BM25, binary
    /// vectors, claims, coverage, or the checkpoint.
    fn recompose_dense_float(&self, record: &CorpusContentRecord) -> CorpusKitResult<()> {
        // The whole-content key is the content ID itself. For passage mode,
        // passages use lexical text only — no dense-text split — so only the
        // whole-document float row is updated here, which is correct for all
        // GLK-attached configurations.
        let key = &record.id;
        let embed_text = record
            .dense_composition_text
            .as_deref()
            .unwrap_or(&record.text);

        // Read-only: recompose registers no claim, so it uses the set the
        // claim writers would register and writes no row for a lane-1 key
        // outside it.
        let claimed = self.desired_claim_set()?;
        let mut rows: Vec<VectorPayloadInput> = Vec::with_capacity(self.slots.len());
        for slot in &self.slots {
            let handle = slot.handle.lock().unwrap();
            let provider = handle.provider();
            if !claimed.contains(&VectorRepresentationKey::new(
                provider.model_id(),
                provider.model_version(),
                1,
            )) {
                continue;
            }
            let (_engram, floats) = provider
                .embed_pair(embed_text)
                .map_err(|e| CorpusKitError::EmbeddingFailed(format!("{e:?}")))?;
            if floats.is_empty() {
                continue;
            }
            rows.push(VectorPayloadInput {
                item_id: key.clone(),
                vector_index: 1,
                // Same encoding as every other float-row writer: the two reserved
                // int8 RI identities store quantized int8, every other model FP32.
                payload: RIRepresentation::storage_payload(&floats, provider.model_id())
                    .map_err(|error| CorpusKitError::EmbeddingFailed(format!("{error:?}")))?,
                model_id: provider.model_id().to_string(),
                model_version: provider.model_version().to_string(),
                // The record's filed date, never the recompose instant.
                filed_at_ms: record.filed_at_millis,
            });
        }
        if !rows.is_empty() {
            self.vector_store
                .add_payloads(&rows)
                .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
        }
        Ok(())
    }
}
