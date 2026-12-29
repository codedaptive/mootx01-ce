//! `VectorStore`: reading span rows by item.

use super::*;

impl VectorStore {
    /// The span rows of every item in `item_ids` under `model_id`, serving
    /// generation only, keyed by item id and ordered by span index.
    ///
    /// Items with no span rows are absent from the result (the rerank stage
    /// keeps them at their lexical rank). Ids are queried in chunks of
    /// `SPAN_QUERY_ID_CHUNK`, so a 1000-item head is two statements. A row
    /// whose payload, scale, or `ext` is malformed is skipped, matching the
    /// store's other read paths (`decode_stored_vector`), because one bad
    /// row must not take a query down.
    pub fn span_vectors(
        &self,
        item_ids: &[&str],
        model_id: &str,
    ) -> Result<BTreeMap<String, Vec<SpanVectorRow>>, SynapseKitError> {
        let mut result: BTreeMap<String, Vec<SpanVectorRow>> = BTreeMap::new();
        if item_ids.is_empty() {
            return Ok(result);
        }
        let _permit = self.admission.ordinary()?;
        let serving_gen = self.serving_generation(model_id)?;
        let mut unique: Vec<&str> = item_ids.to_vec();
        unique.sort_unstable();
        unique.dedup();
        let row_store = self.storage.row_store();
        for chunk in unique.chunks(SPAN_QUERY_ID_CHUNK) {
            let ids: Vec<TypedValue> = chunk.iter().map(|s| TypedValue::Text(s.to_string())).collect();
            let predicate = StoragePredicate::And(vec![
                StoragePredicate::In(Column::new("vectors", "item_id"), ids),
                StoragePredicate::Eq(
                    Column::new("vectors", "model_id"),
                    TypedValue::Text(model_id.to_string()),
                ),
                StoragePredicate::Eq(
                    Column::new("vectors", "kind"),
                    TypedValue::Int(VectorKind::Int8.raw()),
                ),
                StoragePredicate::Eq(
                    Column::new("vectors", "generation"),
                    TypedValue::Int(serving_gen),
                ),
            ]);
            let order = vec![
                OrderClause::new(Column::new("vectors", "item_id"), OrderDirection::Ascending),
                OrderClause::new(Column::new("vectors", "vector_index"), OrderDirection::Ascending),
            ];
            let rows = row_store
                .query("vectors", Some(&predicate), &order, None, None)
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            for row in rows {
                let item = match row.get("item_id") {
                    Some(TypedValue::Text(s)) => s.clone(),
                    _ => continue,
                };
                if let Some(span) = span_row_from(&row) {
                    result.entry(item).or_default().push(span);
                }
            }
        }
        Ok(result)
    }
}
