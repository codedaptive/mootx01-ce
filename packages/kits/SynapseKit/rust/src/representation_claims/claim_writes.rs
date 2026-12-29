//! `VectorRepresentationClaims`: opening the ledger, registering and releasing claims.

use super::*;

impl VectorRepresentationClaims {
    /// Open the claims ledger sharing admission with vector stores on this storage reference.
    pub fn new(storage: Arc<dyn Storage>) -> Self {
        VectorRepresentationClaims { admission: crate::vector_store::shadow_admission(&storage), storage }
    }

    /// Register a claim through the open shadow session belonging to this storage.
    pub fn register_claim_into(
        &self, consumer: &str, key: &VectorRepresentationKey, now_millis: i64,
        rows: &Arc<dyn RowStore>,
    ) -> Result<(), SynapseKitError> {
        let (rows, _operation) = crate::vector_store::claim_session(&self.admission, rows)?;
        Self::register_claim_body(rows.as_ref(), consumer, key, now_millis)
    }

    /// Release a claim through the open shadow session belonging to this storage.
    pub fn release_claim_into(
        &self, consumer: &str, key: &VectorRepresentationKey, rows: &Arc<dyn RowStore>,
    ) -> Result<(), SynapseKitError> {
        let (rows, _operation) = crate::vector_store::claim_session(&self.admission, rows)?;
        Self::release_claim_body(rows.as_ref(), consumer, key)
    }

    pub(super) fn key_predicate(key: &VectorRepresentationKey) -> StoragePredicate {
        StoragePredicate::all(vec![
            StoragePredicate::Eq(
                Column::new("vector_rep_claims", "model_id"),
                TypedValue::Text(key.model_id.clone()),
            ),
            StoragePredicate::Eq(
                Column::new("vector_rep_claims", "model_version"),
                TypedValue::Text(key.model_version.clone()),
            ),
            StoragePredicate::Eq(
                Column::new("vector_rep_claims", "vector_index"),
                TypedValue::Int(key.vector_index as i64),
            ),
        ])
    }

    /// Record that `consumer` produces or consumes `key`. Idempotent
    /// (upsert on the full primary key); re-claiming refreshes `claimed_at`.
    /// `now_millis` is the caller's clock (epoch milliseconds; determinism
    /// discipline — never read the system clock inside the engine).
    pub fn register_claim(
        &self,
        consumer: &str,
        key: &VectorRepresentationKey,
        now_millis: i64,
    ) -> Result<(), SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        Self::register_claim_body(self.storage.row_store().as_ref(), consumer, key, now_millis)
    }

    fn register_claim_body(
        rows: &dyn RowStore, consumer: &str, key: &VectorRepresentationKey, now_millis: i64,
    ) -> Result<(), SynapseKitError> {
        let mut values = BTreeMap::new();
        values.insert("model_id".to_string(), TypedValue::Text(key.model_id.clone()));
        values.insert(
            "model_version".to_string(),
            TypedValue::Text(key.model_version.clone()),
        );
        values.insert(
            "vector_index".to_string(),
            TypedValue::Int(key.vector_index as i64),
        );
        values.insert("consumer".to_string(), TypedValue::Text(consumer.to_string()));
        values.insert("claimed_at".to_string(), TypedValue::Timestamp(now_millis));
        rows.upsert(
                "vector_rep_claims",
                values,
                &[
                    "model_id".to_string(),
                    "model_version".to_string(),
                    "vector_index".to_string(),
                    "consumer".to_string(),
                ],
            )
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        Ok(())
    }

    /// Release `consumer`'s claim on `key`. No-op when not claimed.
    pub fn release_claim(
        &self,
        consumer: &str,
        key: &VectorRepresentationKey,
    ) -> Result<(), SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        Self::release_claim_body(self.storage.row_store().as_ref(), consumer, key)
    }

    fn release_claim_body(rows: &dyn RowStore, consumer: &str, key: &VectorRepresentationKey) -> Result<(), SynapseKitError> {
        let predicate = StoragePredicate::all(vec![
            Self::key_predicate(key),
            StoragePredicate::Eq(
                Column::new("vector_rep_claims", "consumer"),
                TypedValue::Text(consumer.to_string()),
            ),
        ]);
        rows.delete("vector_rep_claims", &predicate)
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        Ok(())
    }

    /// Release every claim held by `consumer` (index teardown).
    pub fn release_all_claims(&self, consumer: &str) -> Result<(), SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        self.storage
            .row_store()
            .delete(
                "vector_rep_claims",
                &StoragePredicate::Eq(
                    Column::new("vector_rep_claims", "consumer"),
                    TypedValue::Text(consumer.to_string()),
                ),
            )
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        Ok(())
    }
}
