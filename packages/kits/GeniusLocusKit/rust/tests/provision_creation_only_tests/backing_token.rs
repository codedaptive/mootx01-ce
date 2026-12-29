// codechi:test rit
// A distinct backing's token is checked as the source's is: one minted for
// another database is refused (GLK and LocusOnly), and a SQLite backing with
// no token is refused even with no tables.

use std::sync::Arc;

use genius_locus_kit::coordinator::{EstateKind, GeniusLocusKitError};
use genius_locus_kit::{EstateBackingStorage, EstateCoordinator};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use uuid::Uuid;

use super::support::{glk_layout_registered, manifest_rows, models, new_source, owner, params, stamp_of, token};
use crate::estate_database_classifier_tests::SqliteConfiguredMemoryStorage;

#[test]
fn a_backing_token_for_another_database_is_refused() {
    let (new_database, store, storage) = new_source();
    let backing: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let elsewhere = token(&InMemoryStorage::with_estate(Uuid::new_v4()));
    let source_manifest = manifest_rows(&storage);
    let mut coord = EstateCoordinator::new();
    let outcome = coord.provision(new_database, store, Arc::clone(&storage),
        Some(EstateBackingStorage { storage: Arc::clone(&backing), new_database: Some(elsewhere) }),
        owner(), params(EstateKind::Glk), models());
    match outcome {
        Err(GeniusLocusKitError::UnderlyingEstateFailure { reason }) => {
            assert_eq!(reason, "the backing new-database token was minted for another database")
        }
        other => panic!("expected the backing token refusal, got {other:?}"),
    }
    assert_eq!(stamp_of(&storage), None, "no source stamp was written");
    assert_eq!(stamp_of(&backing), None, "no backing stamp was written");
    assert_eq!(manifest_rows(&storage), source_manifest, "the source manifest is unchanged");
    assert!(glk_layout_registered(&storage).is_empty(), "no GLK schema was opened on the source");
    assert!(glk_layout_registered(&backing).is_empty(), "no GLK schema was opened on the backing");
    assert!(coord.handles().is_empty(), "no estate was admitted");
}

#[test]
fn a_fresh_sqlite_backing_without_a_token_is_refused() {
    let (new_database, store, storage) = new_source();
    // No tables and no ledger, configured as SQLite: only `sqlite_file` on the
    // path could have made it new, so without a token it is not an estate.
    let backing: Arc<dyn Storage> = Arc::new(SqliteConfiguredMemoryStorage {
        inner: Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())),
        configuration: EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite { path: "/nonexistent/backing.sqlite".to_string(), busy_timeout_secs: 5.0 },
        ),
    });
    assert!(backing.has_no_tables().expect("read the catalog"), "precondition: the backing is empty");
    let source_manifest = manifest_rows(&storage);
    let mut coord = EstateCoordinator::new();
    let outcome = coord.provision(new_database, store, Arc::clone(&storage),
        Some(EstateBackingStorage { storage: Arc::clone(&backing), new_database: None }),
        owner(), params(EstateKind::Glk), models());
    match outcome {
        Err(GeniusLocusKitError::UnderlyingEstateFailure { reason }) => {
            assert_eq!(reason, "backing database is neither new nor current: not an estate (tables but no PersistenceKit ledger)")
        }
        other => panic!("expected the not-an-estate refusal, got {other:?}"),
    }
    assert_eq!(stamp_of(&storage), None, "no source stamp was written");
    assert!(backing.has_no_tables().expect("read the catalog"), "nothing was written to the backing");
    assert_eq!(manifest_rows(&storage), source_manifest, "the source manifest is unchanged");
    assert!(glk_layout_registered(&storage).is_empty(), "no GLK schema was opened on the source");
    assert!(coord.handles().is_empty(), "no estate was admitted");
}

#[test]
fn a_locus_only_backing_token_for_another_database_is_refused() {
    let (new_database, store, storage) = new_source();
    let backing: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let elsewhere = token(&InMemoryStorage::with_estate(Uuid::new_v4()));
    let source_manifest = manifest_rows(&storage);
    let mut coord = EstateCoordinator::new();
    let outcome = coord.provision(new_database, store, Arc::clone(&storage),
        Some(EstateBackingStorage { storage: Arc::clone(&backing), new_database: Some(elsewhere) }),
        owner(), params(EstateKind::LocusOnly), models());
    match outcome {
        Err(GeniusLocusKitError::UnderlyingEstateFailure { reason }) => {
            assert_eq!(reason, "the backing new-database token was minted for another database")
        }
        other => panic!("expected the backing token refusal, got {other:?}"),
    }
    assert_eq!(stamp_of(&storage), None, "no source stamp was written");
    assert_eq!(stamp_of(&backing), None, "no backing stamp was written");
    assert_eq!(manifest_rows(&storage), source_manifest, "the source manifest is unchanged");
    assert!(glk_layout_registered(&storage).is_empty(), "no GLK schema was opened on the source");
    assert!(glk_layout_registered(&backing).is_empty(), "no GLK schema was opened on the backing");
    assert!(coord.handles().is_empty(), "no estate was admitted");
}
