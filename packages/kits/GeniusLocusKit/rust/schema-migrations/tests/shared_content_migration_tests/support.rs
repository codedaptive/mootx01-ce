//! Shared setup for the shared-content migration tests: the clock, estate format reads and
//! writes, a fresh estate, the protected-row probe, SQLite close and reopen, and the removed-source
//! owner checks.

use std::path::Path;
use std::sync::Arc;

use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{Storage, TypedValue};

pub(super) const NOW: i64 = 1_700_000_000_000;
pub(super) fn protected_payload(storage: &Arc<dyn Storage>, item_id: &str) -> Option<Vec<u8>> {
    let rows = storage
        .row_store()
        .query("vectors", None, &[], None, None)
        .ok()?;
    for row in rows {
        if let (
            Some(TypedValue::Text(item)),
            Some(TypedValue::Text(model)),
            Some(TypedValue::Blob(payload)),
        ) = (row.get("item_id"), row.get("model_id"), row.get("payload"))
        {
            if item == item_id && model == "unrelated-lane-v1" {
                return Some(payload.clone());
            }
        }
    }
    None
}
pub(super) fn stored_format(storage: &Arc<dyn Storage>) -> Option<EstateFormatVersion> {
    EstateFormatStore::new(Arc::clone(storage))
        .read_if_present()
        .expect("read estate format")
}

pub(super) fn stamp_format(storage: &Arc<dyn Storage>, version: EstateFormatVersion) {
    EstateFormatStore::new(Arc::clone(storage))
        .stamp(version, NOW)
        .expect("stamp estate format");
}

/// A fresh in-memory estate (no legacy layout) opened through the coordinator.
pub(super) fn open_fresh_estate(owner: &str) -> (EstateCoordinator, genius_locus_kit::handle::EstateHandle, Arc<dyn Storage>) {
    let mut coord = EstateCoordinator::new();
    let backing = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&backing), NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new(owner), 0, 100)
        .expect("open");
    let storage: Arc<dyn Storage> = backing;
    (coord, handle, storage)
}
pub(super) const REMOVED_OWNER: &str = "CorpusKitRemovedSources";
pub(super) const MOVED_OWNER: &str = "CorpusKitRemovedSourcesTestMoved";

/// Close a SQLite estate and its storage so no connection outlives a reopen.
pub(super) fn close_sqlite_estate(
    mut coord: EstateCoordinator,
    handle: &genius_locus_kit::handle::EstateHandle,
    storage: Arc<dyn Storage>,
) {
    coord.close(handle).expect("close the estate");
    storage.close().expect("close the storage");
}

/// Reopen a SQLite estate at `path` through a fresh drawer store and coordinator.
pub(super) fn reopen_sqlite_estate(
    path: &Path,
) -> (
    EstateCoordinator,
    genius_locus_kit::handle::EstateHandle,
    Arc<dyn Storage>,
) {
    let store: Arc<dyn DrawerStore> = Arc::new(
        SqliteDrawerStore::from_path(path.to_string_lossy().as_ref(), NOW, None, 5.0)
            .expect("reopen drawer store"),
    );
    let storage = store.storage().expect("reopened storage");
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(store, OwnerCredentials::new("scm-removed-reopen"), 0, 100)
        .expect("reopen estate");
    (coord, handle, storage)
}

pub(super) fn assert_removed_owner_retained(storage: &Arc<dyn Storage>, when: &str) {
    assert!(
        storage
            .table_exists("removed_sources")
            .expect("probe removed_sources"),
        "{when}: the removed_sources table is retained"
    );
    assert_eq!(
        storage
            .row_store()
            .count("removed_sources", None)
            .expect("count removed rows"),
        0,
        "{when}: the removed rows are cleared"
    );
    assert_eq!(
        storage
            .current_schema_version_for(REMOVED_OWNER)
            .expect("owner ledger"),
        1,
        "{when}: the owner ledger row is kept at version 1"
    );
}

pub(super) fn assert_no_removed_owner(storage: &Arc<dyn Storage>, when: &str) {
    assert!(
        !storage
            .table_exists("removed_sources")
            .expect("probe removed_sources"),
        "{when}: no removed_sources table is created"
    );
    assert_eq!(
        storage
            .current_schema_version_for(REMOVED_OWNER)
            .expect("owner ledger"),
        0,
        "{when}: no owner ledger row is created"
    );
}
