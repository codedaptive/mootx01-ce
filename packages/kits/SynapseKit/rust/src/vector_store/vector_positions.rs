use super::*;
use super::decode_exact_key::decode_exact_key;
use super::exact_key_columns::EXACT_KEY_COLUMNS;
use persistence_kit::in_list_chunks;

impl VectorStore {
    /// Return the exact key of every `vectors` row whose `item_id` is one of
    /// `item_ids`, whatever its generation: serving, a building shadow, or
    /// superseded and not yet reclaimed. Several generations of one position
    /// collapse to one key.
    ///
    /// Reads only through `rows` (pass a transaction block's `txn.row_store()`
    /// to see rows staged in that transaction). Consults no registry, serving
    /// generation or resident state, and takes no shadow admission permit, so it
    /// never refuses as shadow-busy. The ids are deduplicated and read in
    /// `IN (...)` chunks of at most `IN_LIST_CHUNK_SIZE`; an empty `item_ids`
    /// returns an empty set without touching the store.
    ///
    /// Errors: `DecodingFailure` when a matched row's `model_id` is missing or
    /// not text, or its `vector_index` is missing or not an integer in
    /// `0..=u32::MAX`; `StoreUnavailable` when the store refuses the read.
    pub fn vector_positions(
        &self,
        item_ids: &[String],
        rows: &dyn persistence_kit::RowStore,
    ) -> Result<BTreeSet<VectorExactKey>, SynapseKitError> {
        let values: Vec<TypedValue> = item_ids
            .iter()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|id| TypedValue::Text(id.clone()))
            .collect();
        let mut keys = BTreeSet::new();
        for chunk in in_list_chunks(&values) {
            let predicate = StoragePredicate::In(Column::new("vectors", "item_id"), chunk.to_vec());
            let found = rows
                .query_projected("vectors", &EXACT_KEY_COLUMNS, Some(&predicate), &[], None, None)
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            for row in &found {
                keys.insert(decode_exact_key(row)?);
            }
        }
        Ok(keys)
    }
}
