//! The public authorization an authorized context carries.

use crate::v2::memory_list::MemoryListAuthorization;

use super::MemoryListAuthorizedContext;

impl MemoryListAuthorizedContext {
    pub(super) fn public_authorization(&self) -> MemoryListAuthorization {
        MemoryListAuthorization {
            caller_binding: self.caller_binding.clone(),
            context_id: self.context_id.clone(),
            policy_version: self.policy_version.clone(),
        }
    }
}
