// codechi:test rit
// G5 (S-234 R-3): re-provisioning a store that already holds an estate is
// refused before any write, SQLite and InMemory.

use std::sync::Arc;

use genius_locus_kit::coordinator::EstateKind;
use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::EstateCoordinator;
use persistence_kit::inmemory::InMemoryStorage;
use uuid::Uuid;

use super::support::{
    assert_refused, manifest_rows, models, new_source, new_sqlite_source, owner, params, stamp_of, token,
};

#[test]
fn g5_sqlite_re_provisioning_an_existing_estate_is_refused_before_any_write() {
    let scratch = crate::scratch::ScratchDir::new("provision-creation-sqlite-again");
    let (new_database, store, storage) = new_sqlite_source(scratch.path(), "estate.sqlite");
    let mut coord = EstateCoordinator::new();
    coord
        .provision(new_database, Arc::clone(&store), Arc::clone(&storage), None, owner(),
            params(EstateKind::Glk), models())
        .expect("first provision");
    let manifest = manifest_rows(&storage);
    let elsewhere = token(&InMemoryStorage::with_estate(Uuid::new_v4()));
    let mut other = EstateCoordinator::new();
    let outcome = other.provision(elsewhere, store, Arc::clone(&storage), None, owner(),
        params(EstateKind::Glk), models());
    assert_refused(outcome, "source database is not new");
    assert!(other.handles().is_empty(), "no estate was admitted");
    assert_eq!(manifest_rows(&storage), manifest, "the manifest is unchanged");
    assert_eq!(stamp_of(&storage), Some(EstateFormatVersion::CURRENT), "the estate is unchanged");
}

#[test]
fn g5_re_provisioning_an_existing_store_is_refused_before_any_write() {
    let (new_database, store, storage) = new_source();
    let mut coord = EstateCoordinator::new();
    let first = coord
        .provision(new_database, Arc::clone(&store), Arc::clone(&storage), None, owner(),
            params(EstateKind::Glk), models())
        .expect("first provision");
    // A token minted for another database is no licence for this one.
    let manifest = manifest_rows(&storage);
    let elsewhere = token(&InMemoryStorage::with_estate(Uuid::new_v4()));
    let mut other = EstateCoordinator::new();
    let outcome = other.provision(elsewhere, store, Arc::clone(&storage), None, owner(),
        params(EstateKind::Glk), models());
    assert_refused(outcome, "source database is not new");
    assert!(other.handles().is_empty(), "no estate was admitted");
    assert_eq!(manifest_rows(&storage), manifest, "the manifest is unchanged");
    assert_eq!(stamp_of(&storage), Some(EstateFormatVersion::CURRENT), "the estate is unchanged");
    assert_eq!(coord.handles(), vec![first]);
}
