//! `EstateCoordinator::audit_log`: Return a snapshot of the unified audit log for `handle`.

use super::*;

impl EstateCoordinator {
    // MARK: - unified audit log

    /// Return a snapshot of the unified audit log for `handle`.
    ///
    /// The log is a value type, so the returned snapshot is safe to use
    /// without aliasing the registry's copy.
    pub fn audit_log(
        &self,
        handle: &EstateHandle,
    ) -> Result<crate::audit::UnifiedAuditLog, VerbDispatchError> {
        self.audit_logs
            .get(handle)
            .cloned()
            .ok_or(VerbDispatchError::EstateNotOpen {
                estate_uuid: handle.estate_uuid,
            })
    }
}
