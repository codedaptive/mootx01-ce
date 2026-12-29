use uuid::Uuid;

use super::audit_state::AuditState;
use super::{ReadUnderGrantAdmission, ReadUnderGrantCandidate};

/// Audits each restricted or secret candidate once per id and drops every one
/// whose audit failed. Normal and elevated candidates are never audited.
pub fn admit<E>(
    candidates: &[ReadUnderGrantCandidate],
    estate: Uuid,
    grant: Option<Uuid>,
    mut audit: impl FnMut(&ReadUnderGrantCandidate) -> Result<(), E>,
) -> ReadUnderGrantAdmission {
    let mut state = AuditState::default();
    state.round(candidates, estate, grant, &mut audit);
    state.finish(candidates.to_vec())
}
