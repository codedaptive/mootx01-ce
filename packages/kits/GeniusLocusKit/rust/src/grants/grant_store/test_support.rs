// test_support.rs — shared fixtures for the grant store's unit tests: an
// in-memory storage and a minimal grant.

use std::sync::Arc;
use uuid::Uuid;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;

use super::super::grant::{CustodyMode, Grant, GrantLifetime, GrantScope, ReSharePermission};

pub(super) fn make_storage() -> Arc<dyn Storage> {
    Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()))
}

pub(super) fn make_grant(lifetime: GrantLifetime) -> Grant {
    Grant {
        id: Uuid::new_v4(),
        grantee_estate_id: Uuid::new_v4(),
        scope: GrantScope::WholeEstate,
        content_level: 0,
        lifetime,
        custody_mode: CustodyMode::Mediated,
        re_share_permission: ReSharePermission::None,
        inference_remaining_budget: 1000.0,
        issued_at: 1_780_272_000.0, // 2026-06-01T00:00:00Z in Unix epoch seconds
        signature: vec![],
    }
}
