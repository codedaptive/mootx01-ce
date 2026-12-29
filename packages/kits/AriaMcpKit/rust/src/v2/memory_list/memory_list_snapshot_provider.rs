//! `MemoryListSnapshotProvider`: the lower-kit seam of the memory list service.

use uuid::Uuid;

use super::{MemoryListAuthorization, MemoryListError, MemoryListFilter, MemoryListSnapshot};

/// The only lower-kit seam. Production implementations authorize, capture the
/// two PersistenceKit tables atomically, strictly decode/validate their
/// ancestry, apply scope, and return the complete authorized state.
pub trait MemoryListSnapshotProvider: Send + Sync {
    fn authorize(
        &self,
        requested_estate_id: Option<Uuid>,
    ) -> Result<MemoryListAuthorization, MemoryListError>;

    fn capture_authorized_inventory(
        &self,
        authorization: &MemoryListAuthorization,
        wing: &str,
        room: Option<&str>,
        filter: Option<MemoryListFilter>,
    ) -> Result<MemoryListSnapshot, MemoryListError>;

    fn revalidate(&self, authorization: &MemoryListAuthorization) -> Result<(), MemoryListError>;
}
