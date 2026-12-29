use super::*;
use super::decode_exact_key::decode_exact_key;
use super::exact_key_columns::EXACT_KEY_COLUMNS;

impl VectorStore {
    /// Return the exact key of every `vectors` row with this `model_id`,
    /// `vector_index` and `model_version`, whatever its generation: serving, a
    /// building shadow, or superseded and not yet reclaimed. Several
    /// generations of one position collapse to one key.
    ///
    /// Reads only through `rows` (pass a transaction block's `txn.row_store()`
    /// to see rows staged in that transaction), in one query. Consults no
    /// registry, serving generation or resident state, and takes no shadow
    /// admission permit, so it never refuses as shadow-busy.
    ///
    /// Errors: `DecodingFailure` when a matching row's `vector_index` is not an
    /// integer in `0..=u32::MAX`; `StoreUnavailable` when the store refuses the
    /// read. A matching row whose `item_id` is missing or not text is skipped,
    /// not an error.
    pub fn vector_keys(
        &self,
        model_id: &str,
        vector_index: u32,
        model_version: &str,
        rows: &dyn persistence_kit::RowStore,
    ) -> Result<BTreeSet<VectorExactKey>, SynapseKitError> {
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text(model_id.to_string())),
            StoragePredicate::Eq(Column::new("vectors", "vector_index"), TypedValue::Int(i64::from(vector_index))),
            StoragePredicate::Eq(
                Column::new("vectors", "model_version"),
                TypedValue::Text(model_version.to_string()),
            ),
        ]);
        rows.query_projected("vectors", &EXACT_KEY_COLUMNS, Some(&predicate), &[], None, None)
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?
            .iter()
            .filter(|row| matches!(row.get("item_id"), Some(TypedValue::Text(_))))
            .map(decode_exact_key)
            .collect()
    }
}
