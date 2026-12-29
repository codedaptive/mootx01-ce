use super::decode_exact_key::decode_exact_key;
use super::*;

impl VectorStore {
    /// Return whether `model_id` has a row with a decodable exact key and payload
    /// in its serving generation. Reads storage on each call, skipping malformed
    /// rows and returning `StoreUnavailable` if the store refuses the read.
    pub fn has_serving_vectors(&self, model_id: &str) -> Result<bool, SynapseKitError> {
        const PAGE_SIZE: usize = 256;
        let _permit = self.admission.ordinary()?;
        let serving_gen = self.serving_generation(model_id)?;
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text(model_id.to_string())),
            StoragePredicate::Eq(Column::new("vectors", "generation"), TypedValue::Int(serving_gen)),
        ]);
        let order = [OrderClause::ascending(Column::new("vectors", "id"))];
        let rows = self.storage.row_store();
        let mut offset = 0;
        loop {
            let page = rows
                .query("vectors", Some(&predicate), &order, Some(PAGE_SIZE), Some(offset))
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            if page.iter().any(|row| decode_exact_key(row).is_ok() && decode_payload(row).is_ok()) {
                return Ok(true);
            }
            if page.len() < PAGE_SIZE {
                return Ok(false);
            }
            offset += PAGE_SIZE;
        }
    }
}
