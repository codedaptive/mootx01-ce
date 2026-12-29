use super::decode_exact_key::decode_exact_key;
use super::*;
use persistence_kit::in_list_chunks;

impl VectorStore {
    /// Delete and count rows of the named items whose exact key fails to decode,
    /// across all generations. Missing or non-text `item_id` values cannot match
    /// an item-id read. Payload validity does not affect deletion.
    ///
    /// Uses only `rows`, including writes staged in the caller's transaction.
    /// Empty input touches no storage. Store errors return `StoreUnavailable`.
    pub fn delete_undecodable_vectors(
        &self,
        item_ids: &[String],
        rows: &dyn persistence_kit::RowStore,
    ) -> Result<usize, SynapseKitError> {
        let values: Vec<_> = item_ids
            .iter()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|id| TypedValue::Text(id.clone()))
            .collect();
        let mut ids = Vec::new();
        for chunk in in_list_chunks(&values) {
            let predicate = StoragePredicate::In(Column::new("vectors", "item_id"), chunk.to_vec());
            let candidates = rows
                .query_projected(
                    "vectors",
                    &["id", "item_id", "vector_index", "model_id"],
                    Some(&predicate),
                    &[],
                    None,
                    None,
                )
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            ids.extend(
                candidates.iter()
                    .filter(|row| decode_exact_key(row).is_err())
                    .filter_map(|row| row.get("id").cloned()),
            );
        }
        if ids.is_empty() {
            return Ok(0);
        }
        persistence_kit::delete_in_chunks(rows, "vectors", &Column::new("vectors", "id"), &ids, None)
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))
    }
}
