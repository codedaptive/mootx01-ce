//! `VectorRepresentationClaims`: who claims a representation, and what a consumer claims.

use super::*;

impl VectorRepresentationClaims {
    /// The consumers currently claiming `key`, sorted.
    pub fn claimants(&self, key: &VectorRepresentationKey) -> Result<Vec<String>, SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        let rows = self
            .storage
            .row_store()
            .query(
                "vector_rep_claims",
                Some(&Self::key_predicate(key)),
                &[],
                None,
                None,
            )
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        let mut out: Vec<String> = rows
            .iter()
            .filter_map(|row| match row.get("consumer") {
                Some(TypedValue::Text(t)) => Some(t.clone()),
                _ => None,
            })
            .collect();
        out.sort();
        Ok(out)
    }

    /// Every representation key `consumer` currently claims, sorted. A row whose
    /// `vector_index` is missing, not an integer or outside `0..=u32::MAX` is skipped.
    pub fn claims(&self, consumer: &str) -> Result<Vec<VectorRepresentationKey>, SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        let rows = self
            .storage
            .row_store()
            .query(
                "vector_rep_claims",
                Some(&StoragePredicate::Eq(
                    Column::new("vector_rep_claims", "consumer"),
                    TypedValue::Text(consumer.to_string()),
                )),
                &[],
                None,
                None,
            )
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        let mut out: Vec<VectorRepresentationKey> = rows
            .iter()
            .filter_map(|row| {
                let model_id = match row.get("model_id") {
                    Some(TypedValue::Text(t)) => t.clone(),
                    _ => return None,
                };
                let model_version = match row.get("model_version") {
                    Some(TypedValue::Text(t)) => t.clone(),
                    _ => return None,
                };
                let vector_index = match row.get("vector_index") {
                    Some(TypedValue::Int(i)) => match u32::try_from(*i) {
                        Ok(v) => v,
                        Err(_) => return None,
                    },
                    _ => return None,
                };
                Some(VectorRepresentationKey {
                    model_id,
                    model_version,
                    vector_index,
                })
            })
            .collect();
        out.sort();
        Ok(out)
    }

    /// True when `consumer` is the SOLE claimant of `key` — the precondition
    /// for deleting the representation's rows rather than merely releasing
    /// the claim. False when unclaimed.
    pub fn is_exclusive(
        &self,
        consumer: &str,
        key: &VectorRepresentationKey,
    ) -> Result<bool, SynapseKitError> {
        Ok(self.claimants(key)? == vec![consumer.to_string()])
    }

    /// True when no consumer claims `key` — the release-side precondition
    /// for physically deleting a shared representation's remaining rows.
    pub fn is_unclaimed(&self, key: &VectorRepresentationKey) -> Result<bool, SynapseKitError> {
        Ok(self.claimants(key)?.is_empty())
    }
}
