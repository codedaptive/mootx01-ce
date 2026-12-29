//! `VectorStore`: point reads: `get_vector` and `vectors_for_item_ids`.

use super::*;

impl VectorStore {
    /// Fetch the Engram stored under `(item_id, 0, model_id)` at `model_id`'s
    /// serving generation, or `None` when no row exists there; a row at any
    /// other generation is never returned (see `get_payload`).
    pub fn get_vector(
        &self,
        item_id: &str,
        model_id: &str,
    ) -> Result<Option<Engram>, SynapseKitError> {
        match self.get_payload(item_id, 0, model_id)? {
            None => Ok(None),
            Some(payload) => {
                let engram = payload.as_engram()?;
                Ok(Some(engram))
            }
        }
    }

    /// The payloads stored under `(item_id, vector_index, model_id)` for
    /// every id in `item_ids`, serving generation only, keyed by item id.
    ///
    /// The batched twin of `get_payload`: one statement per
    /// `PAYLOAD_QUERY_ID_CHUNK` ids instead of one per id. Ids with no row,
    /// and rows whose payload fails to decode, are absent from the map. The
    /// result is independent of the order and multiplicity of `item_ids`.
    /// The table's `UNIQUE(item_id, vector_index, model_id, generation)`
    /// holds one row per key at the serving generation, so no id maps to
    /// two rows.
    pub fn vectors_for_item_ids(
        &self,
        item_ids: &[String],
        model_id: &str,
        vector_index: usize,
    ) -> Result<std::collections::HashMap<String, VectorPayload>, SynapseKitError> {
        let mut result: std::collections::HashMap<String, VectorPayload> = std::collections::HashMap::new();
        if item_ids.is_empty() {
            return Ok(result);
        }
        let _permit = self.admission.ordinary()?;
        let serving_gen = self.serving_generation(model_id)?;
        // Sorted so the statements a given id set issues are the same on
        // every call; the returned map is order-free either way.
        let mut unique: Vec<&str> = item_ids.iter().map(String::as_str).collect();
        unique.sort_unstable();
        unique.dedup();
        let row_store = self.storage.row_store();
        for chunk in unique.chunks(PAYLOAD_QUERY_ID_CHUNK) {
            let ids: Vec<TypedValue> = chunk.iter().map(|s| TypedValue::Text(s.to_string())).collect();
            let predicate = StoragePredicate::And(vec![
                StoragePredicate::In(Column::new("vectors", "item_id"), ids),
                StoragePredicate::Eq(
                    Column::new("vectors", "vector_index"),
                    TypedValue::Int(vector_index as i64),
                ),
                StoragePredicate::Eq(
                    Column::new("vectors", "model_id"),
                    TypedValue::Text(model_id.to_string()),
                ),
                StoragePredicate::Eq(
                    Column::new("vectors", "generation"),
                    TypedValue::Int(serving_gen),
                ),
            ]);
            let rows = row_store
                .query("vectors", Some(&predicate), &[], None, None)
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            for row in rows {
                let item = match row.get("item_id") {
                    Some(TypedValue::Text(s)) => s.clone(),
                    _ => continue,
                };
                if let Ok(payload) = decode_payload(&row) {
                    result.insert(item, payload);
                }
            }
        }
        Ok(result)
    }
}
