//! `VectorStore::get_payload`: one typed payload by `(item_id, vector_index, model_id)`
//! at the model's serving generation.
use super::*;

impl VectorStore {
    /// Fetch the typed payload stored under `(item_id, vector_index, model_id)`
    /// at `model_id`'s serving generation, or `None` when no row exists there.
    ///
    /// A row at any other generation (superseded and not yet reclaimed, or a
    /// building shadow) is never returned.
    pub fn get_payload(
        &self,
        item_id: &str,
        vector_index: u32,
        model_id: &str,
    ) -> Result<Option<VectorPayload>, SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        let serving_gen = self.serving_generation(model_id)?;
        let predicate = StoragePredicate::all(vec![
            StoragePredicate::Eq(
                Column::new("vectors", "item_id"),
                TypedValue::Text(item_id.to_string()),
            ),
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
        let rows = self
            .storage
            .row_store()
            .query("vectors", Some(&predicate), &[], Some(1), None)
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        match rows.first() {
            None => Ok(None),
            Some(row) => decode_payload(row).map(Some),
        }
    }
}
