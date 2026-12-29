//! `VectorStore`: replacing span sets.

use super::*;

impl VectorStore {
    /// Replace every span row of `(item_id, model_id)` with `spans`,
    /// atomically.
    ///
    /// Deletes the item's existing Int8 rows under `model_id` at the serving
    /// generation and inserts one row per span inside ONE transaction, so a
    /// reader never observes a mix of the old and the new span set. Passing
    /// an empty `spans` removes the item's spans (a drawer whose content
    /// shrank to nothing).
    ///
    /// `filed_at` is the filing instant, passed in (determinism discipline:
    /// the store never reads the clock) and stored through
    /// `TypedValue::Timestamp` unchanged, the same unit the caller uses for
    /// `VectorPayloadInput::filed_at_ms`.
    ///
    /// Errors: `SynapseKitError::InvalidPayload` when the spans disagree on
    /// dimension, carry an empty vector, repeat an index, or invert a word
    /// range; `NonFiniteVector` when a span scale is NaN or infinite (SPEC
    /// B-13g); storage errors surface as `StoreUnavailable`.
    pub fn write_span_vectors(
        &self,
        item_id: &str,
        model_id: &str,
        model_version: &str,
        spans: &[SpanVectorInput],
        filed_at: i64,
    ) -> Result<(), SynapseKitError> {
        self.write_span_vectors_batch(&[SpanVectorWrite { item_id: item_id.to_string(), model_id: model_id.to_string(),
            model_version: model_version.to_string(), spans: spans.to_vec() }], filed_at)
    }

    /// Replace the span rows of every item in `writes`, each exactly as `write_span_vectors` would,
    /// in ONE storage transaction: one commit, and on SQLite one WAL autocheckpoint check, for the
    /// whole batch instead of one per item. A span-encode batch writes its drawers through this.
    ///
    /// All or nothing: every span set is validated before any row is touched, and a failure part
    /// way rolls every item back, so a caller that needs one bad item to cost only itself retries
    /// the items one by one. Empty is a no-op. The batch is one transaction block: another
    /// thread's write waits for it to end instead of joining it, and every write goes through the
    /// block's own row store (PERSISTENCEKIT_SPEC B-2a).
    pub fn write_span_vectors_batch(&self, writes: &[SpanVectorWrite], filed_at: i64) -> Result<(), SynapseKitError> {
        if writes.is_empty() { return Ok(()); }
        for write in writes { validate_span_set(&write.spans, &write.item_id)?; }
        let _permit = self.admission.ordinary()?;
        let _mutation = self.begin_durable_mutation()?;
        let mut serving = std::collections::HashMap::new();
        for write in writes {
            if !serving.contains_key(&write.model_id) {
                serving.insert(write.model_id.clone(), self.serving_generation(&write.model_id)?);
            }
        }
        with_transaction(
            self.storage.as_ref(),
            IsolationLevel::Serializable,
            |txn| {
                let row_store = txn.row_store();
                for write in writes {
                    let serving_gen = serving[&write.model_id];
                    row_store
                        .delete("vectors", &span_rows_predicate(&write.item_id, &write.model_id, serving_gen))
                        .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
                    for span in &write.spans {
                        let mut values = BTreeMap::new();
                        values.insert("id".to_string(), TypedValue::Uuid(Uuid::new_v4()));
                        values.insert("item_id".to_string(), TypedValue::Text(write.item_id.clone()));
                        values.insert("vector_index".to_string(), TypedValue::Int(span.index as i64));
                        values.insert("model_id".to_string(), TypedValue::Text(write.model_id.clone()));
                        values.insert("model_version".to_string(), TypedValue::Text(write.model_version.clone()));
                        values.insert("kind".to_string(), TypedValue::Int(VectorKind::Int8.raw()));
                        values.insert("dim".to_string(), TypedValue::Int(span.int8.len() as i64));
                        values.insert(
                            "payload".to_string(),
                            TypedValue::Blob(span.int8.iter().map(|&q| q as u8).collect()),
                        );
                        values.insert("scale".to_string(), TypedValue::Float(span.scale as f64));
                        values.insert("filed_at".to_string(), TypedValue::Timestamp(filed_at));
                        values.insert(
                            "ext".to_string(),
                            TypedValue::Text(encode_span_ext(span.start_word, span.end_word, &span.content_version)),
                        );
                        values.insert("generation".to_string(), TypedValue::Int(serving_gen));
                        row_store
                            .insert("vectors", values)
                            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
                    }
                }
                Ok(())
            },
            |e| SynapseKitError::StoreUnavailable(e.to_string()),
        )
    }
}
