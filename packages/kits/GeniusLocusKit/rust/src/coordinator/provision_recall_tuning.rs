//! `EstateCoordinator::RECALL_TUNING_META_KEY`: The estate-manifest key carrying the
//! OPTIMIZER-OWNED recall tuning knobs.
//! `EstateCoordinator::provision_recall_tuning`: Provision the optimizer-owned recall tuning on an
//! estate: stored as deterministic (sorted-key) JSON under `"recall_tuning"`.

use super::*;

impl EstateCoordinator {
    /// The estate-manifest key carrying the OPTIMIZER-OWNED recall tuning
    /// knobs.
    pub const RECALL_TUNING_META_KEY: &str = "recall_tuning";

    /// Provision the optimizer-owned recall tuning on an estate: stored as
    /// deterministic (sorted-key) JSON under `"recall_tuning"`. The recall
    /// path consumes it with caller-explicit > provisioned > spec-default
    /// precedence.
    pub fn provision_recall_tuning(
        &self,
        handle: &EstateHandle,
        tuning: &RecallTuningManifest,
    ) -> Result<(), VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        let estate = self.estate_for_verb(handle)?;
        // Sort keys for deterministic JSON output.
        let json = serde_json::to_string(tuning).map_err(|e| {
            VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "provisionRecallTuning".to_string(),
                reason: format!("recall_tuning encode failed: {e}"),
            })
        })?;
        estate
            .set_meta(Self::RECALL_TUNING_META_KEY, &json)
            .map_err(|e| VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "provisionRecallTuning".to_string(),
                reason: format!("provision_recall_tuning set_meta failed: {e}"),
            }))
    }
}
