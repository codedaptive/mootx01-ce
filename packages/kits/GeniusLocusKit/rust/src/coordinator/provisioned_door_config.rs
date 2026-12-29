//! `EstateCoordinator::provisioned_door_config`: Read back the provisioned door-selection config,
//! or `DoorManifest::default()` when the estate carries none (scoring = `MatrixAware`).

use super::*;

impl EstateCoordinator {
    /// Read back the provisioned door-selection config, or `DoorManifest::default()`
    /// when the estate carries none (scoring = `MatrixAware`). Malformed JSON
    /// also returns the default — the same fail-quiet contract as
    /// `provisioned_recall_tuning` and `provisioned_lane_weights`.
    pub fn provisioned_door_config(
        &self,
        handle: &EstateHandle,
    ) -> Result<DoorManifest, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        Ok(estate
            .meta(Self::DOOR_CONFIG_META_KEY)
            .ok()
            .flatten()
            .and_then(|json| serde_json::from_str::<DoorManifest>(&json).ok())
            .unwrap_or_default())
    }
}
