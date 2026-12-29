//! The selected memory mutation authority's proposal-aware memory resolution.

use uuid::Uuid;

use crate::v2::memory_mutations::{V2MemoryMutationAdmission, V2MemoryMutationError, V2ResolvedMemory};

/// The readable drawer's stored id and whether it is still a proposal.
pub(super) fn resolve_memory_with_proposal(
    authority: &super::SelectedMemoryMutationAuthority<'_>,
    admission: &V2MemoryMutationAdmission,
    memory_id: Uuid,
) -> Result<V2ResolvedMemory, V2MemoryMutationError> {
    let drawer = super::readable_drawer::readable_drawer(authority, admission, memory_id)?;
    Ok(V2ResolvedMemory {
        is_proposal: crate::v2::memory_user_only_gate::is_proposal(drawer.state(), drawer.trust()),
        stored_id: drawer.id,
    })
}
