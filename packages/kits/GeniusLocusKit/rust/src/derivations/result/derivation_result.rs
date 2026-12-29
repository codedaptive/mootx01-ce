// derivation_result.rs: the derivation result envelope and its identity.

use serde::{Deserialize, Serialize};

use crate::derivations::{DerivationCoverage, DerivationIdentity, DerivationOutcome, DerivationStoreError, WorkKey};

use super::DerivationArtifactRef;

/// A received type (the envelope): a field added here or to a nested type is
/// classified in `received_json` (`dictionary_positions`, `identifier_positions`,
/// `integer_positions`, `text_positions`, `number_positions`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DerivationResult {
    pub result_id: String,
    pub result_digest: String,
    pub work_key: WorkKey,
    pub producer_device_id: String,
    pub package_id: String,
    pub provider_recipe_id: String,
    pub quality_profile_id: String,
    pub outcome: DerivationOutcome,
    pub coverage: DerivationCoverage,
    pub artifact_refs: Vec<DerivationArtifactRef>,
    pub created_at: i64,
}

impl DerivationResult {
    pub fn new(work_key: WorkKey, producer_device_id: impl Into<String>, package_id: impl Into<String>,
        provider_recipe_id: impl Into<String>, quality_profile_id: impl Into<String>,
        outcome: DerivationOutcome, coverage: DerivationCoverage, artifact_refs: Vec<DerivationArtifactRef>,
        created_at: i64) -> Result<Self, DerivationStoreError> {
        if artifact_refs.iter().map(|a| &a.artifact_id).collect::<std::collections::BTreeSet<_>>().len() != artifact_refs.len() {
            return Err(DerivationStoreError::Invalid("duplicate artifact identity".into()));
        }
        let mut artifact_refs = artifact_refs;
        artifact_refs.sort_by(|a,b| a.artifact_id.cmp(&b.artifact_id));
        let coverage = coverage.normalized();
        let producer_device_id = producer_device_id.into();
        let package_id = package_id.into();
        let provider_recipe_id = provider_recipe_id.into();
        let quality_profile_id = quality_profile_id.into();
        // Every identifier the envelope carries must be ASCII: every receiver
        // refuses a non-ASCII value at these positions
        // (`received_json::identifier_positions`), so an envelope holding one is
        // refused here, when it is built, instead of being written and then
        // refused on this device's own read. `resultId`, `resultDigest` (hex)
        // and `outcome` (an enum) are ASCII by construction.
        let revision = &work_key.source_revision;
        let identifiers = [("producerDeviceId", producer_device_id.as_str()), ("packageId", package_id.as_str()),
            ("providerRecipeId", provider_recipe_id.as_str()), ("qualityProfileId", quality_profile_id.as_str()),
            ("workKey.taskId", work_key.task_id.as_str()), ("workKey.semanticRecipeId", work_key.semantic_recipe_id.as_str()),
            ("workKey.catalogId", work_key.catalog_id.as_str()),
            ("workKey.targetPolicyRevision", work_key.target_policy_revision.as_str()),
            ("workKey.sourceRevision.estateId", revision.estate_id.as_str()),
            ("workKey.sourceRevision.sourceId", revision.source_id.as_str()),
            ("workKey.sourceRevision.contentDigest", revision.content_digest.as_str()),
            ("workKey.sourceRevision.contextRevision", revision.context_revision.as_str())].into_iter()
            .chain(artifact_refs.iter().flat_map(|a| [("artifactRefs.artifactId", a.artifact_id.as_str()),
                ("artifactRefs.kind", a.kind.as_str()), ("artifactRefs.digest", a.digest.as_str())]))
            .chain(coverage.requested_shape_ids.iter().map(|id| ("coverage.requestedShapeIds", id.as_str())))
            // A dictionary position's keys must be ASCII on every read
            // (`received_json::dictionary_positions`), so they are checked here too.
            .chain(coverage.covered_ranges_by_shape.keys().map(|key| ("coverage.coveredRangesByShape", key.as_str())));
        for (key, value) in identifiers {
            if !value.is_ascii() { return Err(DerivationStoreError::Invalid(format!("non-ASCII identifier {key}"))); }
        }
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct IdentityBody<'a> {
            work_key: &'a WorkKey, producer_device_id: &'a str, package_id: &'a str,
            provider_recipe_id: &'a str, quality_profile_id: &'a str,
            outcome: DerivationOutcome, coverage: &'a DerivationCoverage,
            artifact_refs: &'a [DerivationArtifactRef], created_at: i64,
        }
        let body = IdentityBody { work_key: &work_key, producer_device_id: &producer_device_id,
            package_id: &package_id, provider_recipe_id: &provider_recipe_id,
            quality_profile_id: &quality_profile_id, outcome, coverage: &coverage,
            artifact_refs: &artifact_refs, created_at };
        let result_digest = DerivationIdentity::digest("moot.derivation-result.v1", &DerivationIdentity::canonical_data(&body)?);
        let result_id = DerivationIdentity::result_id(&result_digest)?;
        Ok(Self { result_id, result_digest, work_key, producer_device_id, package_id,
            provider_recipe_id, quality_profile_id, outcome, coverage, artifact_refs, created_at })
    }

    pub fn validates_identity(&self) -> Result<bool, DerivationStoreError> {
        Ok(*self == Self::new(self.work_key.clone(), self.producer_device_id.clone(), self.package_id.clone(),
            self.provider_recipe_id.clone(), self.quality_profile_id.clone(), self.outcome,
            self.coverage.clone(), self.artifact_refs.clone(), self.created_at)?)
    }
}
