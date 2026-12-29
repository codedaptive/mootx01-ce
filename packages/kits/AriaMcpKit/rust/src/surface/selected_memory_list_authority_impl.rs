//! `SelectedMemoryListAuthority`'s inherent impl: the authorized context for the selected estate.

use super::*;

impl SelectedMemoryListAuthority<'_> {
    pub(super) fn context(&self) -> crate::v2::memory_list_snapshot_provider::MemoryListAuthorizedContext {
        const CONTEXT: &str = "selected-v2-public";
        const POLICY: &str = "aria-v2-memory-list-public-v1";
        let estate = &self.registry.default;
        let estate_id = selected_memory_list_estate_id(self.registry);
        let generation = format!(
            "v1:{}:{}:{}",
            estate_id.hyphenated(),
            self.registry.server_identity.len(),
            self.registry.server_identity,
        );
        crate::v2::memory_list_snapshot_provider::MemoryListAuthorizedContext {
            estate_id,
            estate_handle: estate.handle.clone(),
            caller_binding: self.registry.server_identity.clone(),
            context_id: CONTEXT.to_owned(),
            policy_version: POLICY.to_owned(),
            authorization_generation: generation,
        }
    }
}
