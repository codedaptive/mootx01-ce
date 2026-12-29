// codechi:test rit
// G5: a distinct backing that holds the ledger and no stamp is refused before
// any write, InMemory and SQLite.

use std::sync::Arc;

use genius_locus_kit::coordinator::EstateKind;
use genius_locus_kit::estate_database_classifier::{classify, EstateDatabaseState};
use genius_locus_kit::{EstateBackingStorage, EstateCoordinator};
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::Storage;
use uuid::Uuid;

use super::support::{
    assert_refused, glk_layout_registered, manifest_rows, models, new_source, new_sqlite_source, owner, params,
    stamp_of, NOW,
};

#[test]
fn g5_a_distinct_backing_with_a_ledger_and_no_stamp_is_refused_before_any_write() {
    let (new_database, store, storage) = new_source();
    // The backing holds a LocusKit layout (so the ledger) and no stamp.
    let backing_storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let _backing_store =
        InMemoryDrawerStore::with_storage(Arc::clone(&backing_storage), NOW, None).expect("backing layout");
    let backing: Arc<dyn Storage> = backing_storage;
    assert_eq!(classify(backing.as_ref()), Ok(EstateDatabaseState::MigrationRequired), "precondition");
    let source_manifest = manifest_rows(&storage);
    let backing_manifest = manifest_rows(&backing);
    let mut coord = EstateCoordinator::new();
    let outcome = coord.provision(new_database, store, Arc::clone(&storage),
        Some(EstateBackingStorage { storage: Arc::clone(&backing), new_database: None }),
        owner(), params(EstateKind::Glk), models());
    assert_refused(outcome, "backing database is neither new nor current");
    assert_eq!(stamp_of(&storage), None, "no source stamp was written");
    assert_eq!(stamp_of(&backing), None, "no backing stamp was written");
    assert_eq!(manifest_rows(&storage), source_manifest, "the source manifest is unchanged");
    assert_eq!(manifest_rows(&backing), backing_manifest, "the backing manifest is unchanged");
    assert!(glk_layout_registered(&storage).is_empty(), "no GLK schema was opened on the source");
    assert!(glk_layout_registered(&backing).is_empty(), "no GLK schema was opened on the backing");
    assert!(coord.handles().is_empty(), "no estate was admitted");
}

#[test]
fn g5_sqlite_a_distinct_backing_with_a_ledger_and_no_stamp_is_refused_before_any_write() {
    let scratch = crate::scratch::ScratchDir::new("provision-creation-sqlite-backing");
    let (new_database, store, storage) = new_sqlite_source(scratch.path(), "source.sqlite");
    // The backing file holds a LocusKit layout (so the ledger) and no stamp.
    let (_, _backing_store, backing) = new_sqlite_source(scratch.path(), "backing.sqlite");
    assert_eq!(classify(backing.as_ref()), Ok(EstateDatabaseState::MigrationRequired), "precondition");
    let source_manifest = manifest_rows(&storage);
    let mut coord = EstateCoordinator::new();
    let outcome = coord.provision(new_database, store, Arc::clone(&storage),
        Some(EstateBackingStorage { storage: Arc::clone(&backing), new_database: None }),
        owner(), params(EstateKind::Glk), models());
    assert_refused(outcome, "backing database is neither new nor current");
    assert_eq!(stamp_of(&storage), None, "no source stamp was written");
    assert_eq!(stamp_of(&backing), None, "no backing stamp was written");
    assert_eq!(manifest_rows(&storage), source_manifest, "the source manifest is unchanged");
    assert!(glk_layout_registered(&storage).is_empty(), "no GLK schema was opened on the source");
    assert!(glk_layout_registered(&backing).is_empty(), "no GLK schema was opened on the backing");
    assert!(coord.handles().is_empty(), "no estate was admitted");
}
