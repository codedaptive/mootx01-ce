//! `EstateCoordinator::provisioned_lane_weights`: Read back the provisioned default lane weights,
//! or empty when the estate carries none (or the stored JSON is malformed — the same fail-quiet
//! contract the recall path applies).

use super::*;

impl EstateCoordinator {
    /// Read back the provisioned default lane weights, or empty when the
    /// estate carries none (or the stored JSON is malformed — the same
    /// fail-quiet contract the recall path applies).
    pub fn provisioned_lane_weights(
        &self,
        handle: &EstateHandle,
    ) -> Result<std::collections::HashMap<String, f32>, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        Ok(estate
            .meta(Self::LANE_WEIGHTS_META_KEY)
            .ok()
            .flatten()
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default())
    }
}
