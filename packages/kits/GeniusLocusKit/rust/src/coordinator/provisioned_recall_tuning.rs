//! `EstateCoordinator::provisioned_recall_tuning`: Read back the provisioned recall tuning, or the
//! spec-default manifest when the estate carries none (or the stored JSON is malformed — the same
//! fail-quiet contract the recall path applies).

use super::*;

impl EstateCoordinator {
    /// Read back the provisioned recall tuning, or the spec-default manifest
    /// when the estate carries none (or the stored JSON is malformed — the
    /// same fail-quiet contract the recall path applies).
    pub fn provisioned_recall_tuning(
        &self,
        handle: &EstateHandle,
    ) -> Result<RecallTuningManifest, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        Ok(estate
            .meta(Self::RECALL_TUNING_META_KEY)
            .ok()
            .flatten()
            .and_then(|json| serde_json::from_str::<RecallTuningManifest>(&json).ok())
            .unwrap_or_default())
    }
}
