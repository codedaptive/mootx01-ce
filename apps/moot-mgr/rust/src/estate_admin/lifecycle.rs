// `EstateAdmin`'s lifecycle verbs: quiesce and drain a hosted estate.

use genius_locus_kit::EstateMountState;

use super::raw_values::mount_state_raw;
use super::{glk_error_reason, AdminError, EstateAdmin};
use crate::admin_payloads::{EstateAdminResult, EstateLifecycleRequest};

impl EstateAdmin {
    /// Quiesce a hosted estate — stop accepting new work, keep it mounted.
    pub fn quiesce(
        &mut self,
        request: &EstateLifecycleRequest,
    ) -> Result<EstateAdminResult, AdminError> {
        let handle = self.handle_for(&request.estate_uuid)?;
        self.coordinator
            .quiesce(&handle)
            .map_err(|e| AdminError::EngineFailure {
                reason: glk_error_reason(&e),
            })?;
        let state = self
            .coordinator
            .mount_state(&handle)
            .unwrap_or(EstateMountState::Quiesced);
        Ok(EstateAdminResult {
            ok: true,
            detail: "quiesced".to_string(),
            estate_uuid: Some(request.estate_uuid.clone()),
            mount_state: Some(mount_state_raw(state).to_string()),
        })
    }

    /// Drain a hosted estate — wait for in-flight work, then quiesce.
    pub fn drain(
        &mut self,
        request: &EstateLifecycleRequest,
    ) -> Result<EstateAdminResult, AdminError> {
        let handle = self.handle_for(&request.estate_uuid)?;
        self.coordinator
            .drain(&handle)
            .map_err(|e| AdminError::EngineFailure {
                reason: glk_error_reason(&e),
            })?;
        let state = self
            .coordinator
            .mount_state(&handle)
            .unwrap_or(EstateMountState::Quiesced);
        Ok(EstateAdminResult {
            ok: true,
            detail: "drained".to_string(),
            estate_uuid: Some(request.estate_uuid.clone()),
            mount_state: Some(mount_state_raw(state).to_string()),
        })
    }
}
