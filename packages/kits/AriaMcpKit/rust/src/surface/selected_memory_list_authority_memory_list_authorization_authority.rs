//! `SelectedMemoryListAuthority`'s `MemoryListAuthorizationAuthority` impl.

use super::*;

impl crate::v2::memory_list_snapshot_provider::MemoryListAuthorizationAuthority
    for SelectedMemoryListAuthority<'_>
{
    fn authorize_memory_list(
        &self,
        requested_estate_id: Option<Uuid>,
    ) -> Result<crate::v2::memory_list_snapshot_provider::MemoryListAuthorizedContext, crate::v2::memory_list::MemoryListError> {
        if requested_estate_id.is_some_and(|estate_id| estate_id != selected_memory_list_estate_id(self.registry)) {
            return Err(crate::v2::memory_list::MemoryListError::operational(
                "invalid_argument",
                "The requested estate is not available to this caller.",
                false,
            ));
        }
        Ok(self.context())
    }

    fn revalidate_memory_list(
        &self,
        authorization: &crate::v2::memory_list::MemoryListAuthorization,
    ) -> Result<crate::v2::memory_list_snapshot_provider::MemoryListAuthorizedContext, crate::v2::memory_list::MemoryListError> {
        let context = self.context();
        let expected = crate::v2::memory_list::MemoryListAuthorization {
            caller_binding: context.caller_binding.clone(),
            context_id: context.context_id.clone(),
            policy_version: context.policy_version.clone(),
        };
        if *authorization != expected {
            return Err(crate::v2::memory_list::MemoryListError::operational(
                "inventory_unavailable",
                "The complete authorized memory inventory is unavailable.",
                true,
            ));
        }
        Ok(context)
    }
}
