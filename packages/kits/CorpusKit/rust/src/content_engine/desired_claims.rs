// desired_claims.rs: the engine's desired representation claims: their
// registration (`register_claims`, `register_desired_claims`) and the set
// computed from each slot's provider and the coverage table under the
// `desired_claim_keys` rule.
//
// Tests: rust/tests/content_engine_tests/attached_and_claims.rs engine_claims_its_representations.

use super::*;

impl CorpusContentEngine {
    /// Register this engine's desired representation claims at `now_millis`
    /// (idempotent, the `CLAIMED_LANES` rule): a released lane-1 claim on a
    /// covered model is not re-created. Releases nothing.
    pub fn register_claims(&self, now_millis: i64) -> CorpusKitResult<()> {
        self.register_desired_claims(now_millis).map(|_| ())
    }

    /// Register every desired claim at `now_millis`, held ones included so
    /// their claimed_at is refreshed, and return the set. The indexing
    /// writers call it before their first coverage write and write a slot's
    /// float row only while the set holds its lane-1 key.
    pub(crate) fn register_desired_claims(
        &self,
        now_millis: i64,
    ) -> CorpusKitResult<BTreeSet<VectorRepresentationKey>> {
        let desired = self.desired_claim_set()?;
        for key in &desired {
            self.claims
                .register_claim(CLAIMS_CONSUMER, key, now_millis)
                .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
        }
        Ok(desired)
    }

    /// The desired claims for the current slots against the claims this
    /// consumer holds now. Reads only.
    pub(super) fn desired_claim_set(&self) -> CorpusKitResult<BTreeSet<VectorRepresentationKey>> {
        let existing: BTreeSet<_> = self
            .claims
            .claims(CLAIMS_CONSUMER)
            .map_err(|error| CorpusKitError::StoreUnavailable(format!("{error:?}")))?
            .into_iter()
            .collect();
        self.desired_claims(&self.slot_providers(), &existing)
    }

    /// Each slot's provider (model_id, model_version), in slot order.
    pub(super) fn slot_providers(&self) -> Vec<(String, String)> {
        self.slots
            .iter()
            .map(|slot| {
                let handle = slot.handle.lock().unwrap();
                let provider = handle.provider();
                (provider.model_id().to_string(), provider.model_version().to_string())
            })
            .collect()
    }

    /// `desired_claim_keys` for this engine's mode, probing its coverage table.
    pub(super) fn desired_claims(
        &self,
        slot_providers: &[(String, String)],
        existing: &BTreeSet<VectorRepresentationKey>,
    ) -> CorpusKitResult<BTreeSet<VectorRepresentationKey>> {
        desired_claim_keys(
            slot_providers,
            self.configuration.mode() == CorpusOperatingMode::Attached,
            existing,
            |model_id| self.has_coverage_row(model_id),
        )
    }

    /// Whether any coverage row names `model_id`: a limit-1 probe, never a count,
    /// because the table's key is (content_id, model_id) and a count scans it.
    fn has_coverage_row(&self, model_id: &str) -> CorpusKitResult<bool> {
        let rows = self
            .storage
            .row_store()
            .query_projected(
                "corpus_provider_coverage",
                &["model_id"],
                Some(&StoragePredicate::Eq(
                    Column::new("corpus_provider_coverage", "model_id"),
                    TypedValue::Text(model_id.to_string()),
                )),
                &[],
                Some(1),
                None,
            )
            .map_err(|error| CorpusKitError::StoreUnavailable(format!("{error:?}")))?;
        Ok(!rows.is_empty())
    }
}
