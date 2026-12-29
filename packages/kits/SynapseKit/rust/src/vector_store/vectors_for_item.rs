//! `VectorStore::vectors_for_item`: one `item_id`'s rows at each model's serving
//! generation, ordered by `filed_at` ASC.
use super::*;

impl VectorStore {
    /// Return `item_id`'s rows at each model's serving generation, ordered by
    /// `filed_at` ASC.
    ///
    /// A row at any other generation (superseded and not yet reclaimed, or a
    /// building shadow) is never returned.
    pub fn vectors_for_item(
        &self,
        item_id: &str,
    ) -> Result<Vec<StoredVector>, SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        // The read spans every model for this item, so it takes the table-wide
        // predicate that pins each model to its own serving generation.
        let gen_filter = self.serving_gen_predicate()?;
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::Eq(
                Column::new("vectors", "item_id"),
                TypedValue::Text(item_id.to_string()),
            ),
            gen_filter,
        ]);
        let order = vec![OrderClause::new(
            Column::new("vectors", "filed_at"),
            OrderDirection::Ascending,
        )];
        let rows = self
            .storage
            .row_store()
            .query("vectors", Some(&predicate), &order, None, None)
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        let mut out = Vec::new();
        for row in rows {
            if let Some(sv) = decode_stored_vector(&row)? {
                out.push(sv);
            }
        }
        Ok(out)
    }
}
