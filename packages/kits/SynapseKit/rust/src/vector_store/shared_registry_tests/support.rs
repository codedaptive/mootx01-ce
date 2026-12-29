//! Shared setup of the shared-registry tests.

use super::*;

pub(super) fn in_memory() -> Arc<dyn Storage> {
    Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()))
}

/// The address of the object behind a storage `Arc`, the registry's key.
pub(super) fn storage_address(storage: &Arc<dyn Storage>) -> *const () {
    Arc::as_ptr(storage) as *const ()
}
