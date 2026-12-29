//! `EstateCoordinator::LANE_WEIGHTS_META_KEY`: The estate-manifest key carrying the OPTIMIZER-OWNED
//! default lane weights.
//! `EstateCoordinator::provision_lane_weights`: Provision the optimizer-owned default lane weights
//! on an estate: stored as deterministic (sorted-key) JSON under `lane_weights`.

use super::*;

impl EstateCoordinator {
    /// The estate-manifest key carrying the OPTIMIZER-OWNED default lane
    /// weights.
    pub const LANE_WEIGHTS_META_KEY: &str = "lane_weights";

    /// Provision the optimizer-owned default lane weights on an estate:
    /// stored as deterministic (sorted-key) JSON under `lane_weights`. The
    /// recall path consumes it with shape-explicit > provisioned > 1.0
    /// precedence. The product never computes these weights — the quality
    /// optimizer emits them (benchmarker/optimizer split).
    pub fn provision_lane_weights(
        &self,
        handle: &EstateHandle,
        weights: &std::collections::BTreeMap<String, f32>,
    ) -> Result<(), VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        let estate = self.estate_for_verb(handle)?;
        let json = serde_json::to_string(weights).map_err(|e| {
            VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "provisionLaneWeights".to_string(),
                reason: format!("lane_weights encode failed: {e}"),
            })
        })?;
        estate
            .set_meta(Self::LANE_WEIGHTS_META_KEY, &json)
            .map_err(|e| VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "provisionLaneWeights".to_string(),
                reason: format!("provision_lane_weights set_meta failed: {e}"),
            }))
    }
}
