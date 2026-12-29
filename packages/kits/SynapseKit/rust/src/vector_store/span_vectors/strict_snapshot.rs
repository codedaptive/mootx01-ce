//! `VectorStore`: strict span-row snapshots and their revalidation.

use super::*;

impl VectorStore {
    /// Read every requested serving-generation span row without discarding
    /// malformed rows, returning a receipt that strict transcript rerank can
    /// revalidate before publishing a result.
    ///
    /// This is intentionally separate from `span_vectors`: generic recall
    /// keeps its established tolerant behaviour. A strict caller rejects a
    /// nonempty `malformed_rows` collection and validates the receipt again
    /// after scoring.
    pub fn strict_span_vector_snapshot(
        &self,
        item_ids: &[&str],
        model_id: &str,
    ) -> Result<StrictSpanVectorSnapshot, SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        let serving_generation = self.serving_generation(model_id)?;
        if item_ids.is_empty() {
            return Ok(StrictSpanVectorSnapshot {
                model_id: model_id.to_string(),
                serving_generation,
                rows: BTreeMap::new(),
                malformed_rows: Vec::new(),
            });
        }
        let mut result: BTreeMap<String, Vec<SpanVectorRow>> = BTreeMap::new();
        let mut malformed_rows = Vec::new();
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
                    Column::new("vectors", "generation"), TypedValue::Int(serving_generation),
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
                let item_id = match row.get("item_id") {
                    Some(TypedValue::Text(item_id)) => item_id.clone(),
                    // The predicate can only match requested text ids. Keep
                    // this guard for a damaged storage backend without
                    // inventing an id that the caller did not request.
                    _ => continue,
                };
                match span_row_from(&row) {
                    Some(span) => result.entry(item_id).or_default().push(span),
                    None => malformed_rows.push(StrictSpanVectorMalformedRow {
                        item_id,
                        index: span_row_index(&row),
                    }),
                }
            }
        }
        Ok(StrictSpanVectorSnapshot {
            model_id: model_id.to_string(),
            serving_generation,
            rows: result,
            malformed_rows,
        })
    }

    /// Whether `snapshot` still names this model's serving generation.
    /// Content freshness is deliberately separate and remains a strict caller
    /// responsibility for every returned row.
    pub fn revalidates_strict_span_vector_snapshot(
        &self,
        snapshot: &StrictSpanVectorSnapshot,
    ) -> Result<bool, SynapseKitError> {
        Ok(self.serving_generation(&snapshot.model_id)? == snapshot.serving_generation)
    }
}
