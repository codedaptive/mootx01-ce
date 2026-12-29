//! `EstateCoordinator::set_audit_log`: Install a pre-built audit log for `handle` (the hydration
//! path uses this after replaying the durable audit trail).

use super::*;

impl EstateCoordinator {
    /// Install a pre-built audit log for `handle` (the hydration path uses
    /// this after replaying the durable audit trail).
    pub(crate) fn set_audit_log(
        &mut self,
        handle: &EstateHandle,
        log: crate::audit::UnifiedAuditLog,
    ) {
        self.audit_logs.insert(*handle, log);
    }
}
