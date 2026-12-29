//! `EstateCoordinator::DOOR_CONFIG_META_KEY`: The estate-manifest key carrying the OPTIMIZER-OWNED
//! door-selection config (A1 per-corpus static config tier).
//! `EstateCoordinator::provision_door_config`: Provision the optimizer-owned door-selection config
//! on an estate: stored as deterministic JSON under `"door_config"`.

use super::*;

impl EstateCoordinator {
    /// The estate-manifest key carrying the OPTIMIZER-OWNED door-selection
    /// config (A1 per-corpus static config tier).
    ///
    /// The quality optimizer emits a `DoorManifest` JSON object under this
    /// key after a full-coverage arm comparison. Absent key → spec-default
    /// `DoorManifest` (scoring = `MatrixAware`). No estate migration required.
    pub const DOOR_CONFIG_META_KEY: &str = "door_config";

    /// Provision the optimizer-owned door-selection config on an estate:
    /// stored as deterministic JSON under `"door_config"`. The recall path
    /// consumes it with precedence:
    ///   explicit door arg > explicit scoring arg > provisioned estate default > matrixAware
    ///
    /// The product never computes or overrides the selection — the benchmarker/
    /// optimizer split means the optimizer emits it, the product reads it.
    pub fn provision_door_config(
        &self,
        handle: &EstateHandle,
        config: &DoorManifest,
    ) -> Result<(), VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        let estate = self.estate_for_verb(handle)?;
        let json = serde_json::to_string(config).map_err(|e| {
            VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "provisionDoorConfig".to_string(),
                reason: format!("door_config encode failed: {e}"),
            })
        })?;
        estate
            .set_meta(Self::DOOR_CONFIG_META_KEY, &json)
            .map_err(|e| VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "provisionDoorConfig".to_string(),
                reason: format!("provision_door_config set_meta failed: {e}"),
            }))
    }
}
