//! `MemoryListAuthorizationAuthority`: the injected admission and generation
//! authority of the production memory list provider.

use uuid::Uuid;

use crate::v2::memory_list::{MemoryListAuthorization, MemoryListError};

use super::MemoryListAuthorizedContext;

/// Injected admission and generation authority. Its implementation belongs to
/// selected-surface wiring, where the real caller, request context, policy,
/// expiry, and selected estate are available.
pub trait MemoryListAuthorizationAuthority: Send + Sync {
    fn authorize_memory_list(
        &self,
        requested_estate_id: Option<Uuid>,
    ) -> Result<MemoryListAuthorizedContext, MemoryListError>;

    fn revalidate_memory_list(
        &self,
        authorization: &MemoryListAuthorization,
    ) -> Result<MemoryListAuthorizedContext, MemoryListError>;
}
