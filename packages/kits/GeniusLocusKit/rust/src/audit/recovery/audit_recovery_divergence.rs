// audit/recovery/audit_recovery_divergence.rs — every row mismatch a
// verification found.

use super::RowMismatch;

#[derive(Clone, Debug, Eq, PartialEq, Default)]
pub struct AuditRecoveryDivergence {
    pub mismatches: Vec<RowMismatch>,
}

impl AuditRecoveryDivergence {
    pub fn is_empty(&self) -> bool {
        self.mismatches.is_empty()
    }
}
