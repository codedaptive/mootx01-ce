//! `V2MemoryMutationAuthority`: the surface-owned admission and target
//! resolution seam of the memory mutation service.

use uuid::Uuid;

use super::{V2MemoryMutationAdmission, V2MemoryMutationError, V2MemoryMutationOperation, V2ResolvedMemory};

/// Surface-owned authority.  A refusal comes before any target is resolved,
/// so the public renderer's answer to it says nothing about a row and an
/// operation cannot become an existence oracle.
pub trait V2MemoryMutationAuthority: Send + Sync {
    fn admit(
        &self,
        operation: V2MemoryMutationOperation,
        requested_estate_id: Option<Uuid>,
    ) -> Result<V2MemoryMutationAdmission, ()>;

    fn revalidate(&self, admission: &V2MemoryMutationAdmission) -> Result<(), ()>;

    /// Resolve a caller-supplied UUID to the stored id text of an admissible
    /// drawer: the row is looked up in every spelling of the id
    /// (`locus_kit::id_binding::id_spellings`) and its `drawers.id` is returned
    /// exactly as stored, so the lower call names the row the store holds.
    /// Returns `Err(NotFound)` when no row matches OR when the row's
    /// sensitivity exceeds `admission.maximum_sensitivity`.  Both cases are
    /// indistinguishable to the caller (oracle-closure).
    fn resolve_memory(
        &self,
        admission: &V2MemoryMutationAdmission,
        memory_id: Uuid,
    ) -> Result<String, V2MemoryMutationError>;

    /// As `resolve_memory`, with the same ceiling and the same `NotFound` for
    /// an absent or above-ceiling row, and also whether the row is a proposal
    /// (`memory_user_only_gate::is_proposal`). The proposal is read only after
    /// the ceiling clears, so it never reveals a row the caller cannot read.
    fn resolve_memory_with_proposal(
        &self,
        admission: &V2MemoryMutationAdmission,
        memory_id: Uuid,
    ) -> Result<V2ResolvedMemory, V2MemoryMutationError>;

    /// Resolve a caller-supplied UUID to the stored id text of a drawer by
    /// identity alone, looked up in every spelling of the id:
    /// `Err(NotFound)` only when no row matches. The tombstone (`erase`)
    /// resolves through this, never `resolve_memory`, because its unlock
    /// check runs inside the storage transaction and a record above the
    /// caller's unlock is skipped and counted, never a not-found refusal
    /// (LOCUSKIT_SPEC § B-8c).
    fn resolve_memory_identity(
        &self,
        admission: &V2MemoryMutationAdmission,
        memory_id: Uuid,
    ) -> Result<String, V2MemoryMutationError>;
}
