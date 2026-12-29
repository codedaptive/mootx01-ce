//! `SelectedMemoryMutationAuthority`'s `V2MemoryMutationAuthority` impl.

use super::*;

impl crate::v2::memory_mutations::V2MemoryMutationAuthority
    for SelectedMemoryMutationAuthority<'_>
{
    fn admit(
        &self,
        _operation: crate::v2::memory_mutations::V2MemoryMutationOperation,
        requested_estate_id: Option<Uuid>,
    ) -> Result<crate::v2::memory_mutations::V2MemoryMutationAdmission, ()> {
        let estate = &self.registry.default;
        if requested_estate_id.is_some_and(|estate_id| estate_id != estate.estate_id) {
            return Err(());
        }
        Ok(crate::v2::memory_mutations::V2MemoryMutationAdmission {
            estate_id: estate.estate_id,
            estate_handle: estate.handle.clone(),
            caller_binding: self.caller_binding.clone(),
            now_millis: self.now_millis,
            authorization_generation: format!(
                "selected-v2-public:{}:{}",
                estate.estate_id.hyphenated(), self.caller_binding.audit_name(),
            ),
            maximum_sensitivity: self.maximum_sensitivity,
        })
    }

    fn revalidate(
        &self,
        admission: &crate::v2::memory_mutations::V2MemoryMutationAdmission,
    ) -> Result<(), ()> {
        let estate = &self.registry.default;
        (admission.estate_id == estate.estate_id
            && admission.caller_binding == *self.caller_binding)
            .then_some(())
            .ok_or(())
    }

    fn resolve_memory(
        &self,
        admission: &crate::v2::memory_mutations::V2MemoryMutationAdmission,
        memory_id: Uuid,
    ) -> Result<String, crate::v2::memory_mutations::V2MemoryMutationError> {
        Ok(readable_drawer::readable_drawer(self, admission, memory_id)?.id)
    }

    fn resolve_memory_with_proposal(
        &self,
        admission: &crate::v2::memory_mutations::V2MemoryMutationAdmission,
        memory_id: Uuid,
    ) -> Result<crate::v2::memory_mutations::V2ResolvedMemory, crate::v2::memory_mutations::V2MemoryMutationError> {
        resolve_memory_with_proposal::resolve_memory_with_proposal(self, admission, memory_id)
    }

    fn resolve_memory_identity(
        &self,
        admission: &crate::v2::memory_mutations::V2MemoryMutationAdmission,
        memory_id: Uuid,
    ) -> Result<String, crate::v2::memory_mutations::V2MemoryMutationError> {
        // Identity only: the tombstone's unlock check runs inside the storage
        // transaction, where a record above the unlock is skipped and counted
        // (LOCUSKIT_SPEC § B-8c).
        Ok(self.stored_drawer(admission, memory_id)?.id)
    }
}
