//! The user-only confirm gate of the v2 memory mutation service.

use uuid::Uuid;

use super::memory_mutations::{V2MemoryMutationAdmission, V2MemoryMutationAuthority, V2MemoryMutationError};

/// The stored id of a memory the caller may confirm. The proposal is read
/// only after the ceiling gate, so absent and above-ceiling rows stay
/// `NotFound`; the refusal reveals only a readable row's lifecycle.
pub(crate) fn resolve_confirmable<A: V2MemoryMutationAuthority + ?Sized>(authority: &A, admission: &V2MemoryMutationAdmission, memory_id: Uuid) -> Result<String, V2MemoryMutationError> {
    let resolved = authority.resolve_memory_with_proposal(admission, memory_id)?;
    if resolved.is_proposal && !admission.caller_binding.is_user() {
        return Err(V2MemoryMutationError::UserOnlyConfirm);
    }
    Ok(resolved.stored_id)
}
