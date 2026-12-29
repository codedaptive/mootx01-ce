// codechi:test rit
//!
//! - G1: a database the classifier read as new before the store opened takes
//!   the current layout: stamp CURRENT, the six current-layout schemas
//!   registered.
//! - G2: an initialized database with no stamp row is `MigrationRequired`
//!   from both chain entries, and nothing is written: no stamp, no derivation,
//!   binding, lexicon, canonical value or worker schema.
//! - G4: a token taken before a stamp was written cannot be spent: the
//!   creation entry refuses with `NotNewDatabase` and writes nothing.
//!
//! The Swift twin is Tests/GeniusLocusKitMigrationsTests/CreationEntryTests.swift.

use std::path::Path;
use std::sync::Arc;

use corpus_kit_providers::default_ensemble;
use genius_locus_kit::estate_database_classifier::{classify, sqlite_file, EstateDatabaseState};
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion, MigrationRequiredCause};
use genius_locus_kit::{EstateCoordinator, EstateHandle, NewEstateDatabase};
use genius_locus_kit_migrations::{MigrationChainError, MigrationChainExt};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{SchemaDeclaration, Storage};
use uuid::Uuid;

use crate::scratch::ScratchDir;

const NOW: i64 = 1_790_400_000_000;
const OWNER: &str = "creation-entry";
const DB: &str = "estate.sqlite";

/// The six schemas the creation entry opens, besides the format stamp.
fn current_layout() -> Vec<SchemaDeclaration> {
    vec![
        genius_locus_kit::hydration::composite_schema(),
        genius_locus_kit::derivations::DerivationStore::schema_declaration(),
        locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration(),
        corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration(),
        locus_kit::fact_enumeration::FactCanonicalValueStore::schema_declaration(),
        genius_locus_kit::preferred_worker::PreferredWorkerStore::schema_declaration(),
    ]
}

/// The layout schemas a refusal must leave unregistered. The composite is
/// left out: LocusKit's store open registers tables of its own.
fn layout_after_the_store() -> Vec<SchemaDeclaration> {
    current_layout().into_iter().skip(1).collect()
}

fn stamp_of(storage: &Arc<dyn Storage>) -> Option<EstateFormatVersion> {
    EstateFormatStore::new(Arc::clone(storage)).read_if_present().expect("read the stamp")
}

fn registered(storage: &Arc<dyn Storage>, schema: &SchemaDeclaration) -> i32 {
    storage.current_schema_version_for(&schema.kit_id).expect("read the ledger")
}

fn assert_nothing_created(storage: &Arc<dyn Storage>) {
    assert_eq!(stamp_of(storage), None, "no stamp was written");
    for schema in layout_after_the_store() {
        assert_eq!(registered(storage, &schema), 0, "{} was not created", schema.kit_id);
    }
}

fn open(store: Arc<dyn DrawerStore>) -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>) {
    let storage = store.storage().expect("the store exposes its storage");
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(store, OwnerCredentials::new(OWNER), 0, 100).expect("open the estate");
    (coord, handle, storage)
}

/// An InMemory estate. `classify` runs before the store opens on the storage;
/// its result is returned with the opened estate.
fn in_memory_estate() -> (EstateDatabaseState, EstateCoordinator, EstateHandle, Arc<dyn Storage>) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let state = classify(storage.as_ref()).expect("classify before the store opens");
    let store = InMemoryDrawerStore::with_storage(storage, NOW, None).expect("in-memory drawer store");
    let (coord, handle, storage) = open(Arc::new(store));
    (state, coord, handle, storage)
}

/// A SQLite estate at `dir/estate.sqlite`. `sqlite_file` runs before the
/// store opens on the path; its result is returned with the opened estate.
fn sqlite_estate(dir: &Path) -> (Option<NewEstateDatabase>, EstateCoordinator, EstateHandle, Arc<dyn Storage>) {
    let path = dir.join(DB);
    let token = sqlite_file(&path).expect("classify the path before the store opens");
    let store = SqliteDrawerStore::from_path(&path.display().to_string(), NOW, None, 5.0).expect("open the estate");
    let (coord, handle, storage) = open(Arc::new(store));
    (token, coord, handle, storage)
}

fn assert_current_layout(storage: &Arc<dyn Storage>) {
    assert_eq!(stamp_of(storage), Some(EstateFormatVersion::CURRENT), "the new database is stamped current");
    for schema in current_layout() {
        assert!(registered(storage, &schema) > 0, "{} is registered", schema.kit_id);
    }
}

// G1 ------------------------------------------------------------------------

#[test]
fn a_token_minted_for_another_database_is_refused_by_create_current_layout() {
    let source = InMemoryStorage::with_estate(Uuid::new_v4());
    let state = classify(&source).expect("classify the token's database");
    let EstateDatabaseState::New(token) = state else { panic!("new, got {state:?}") };
    let (_, mut coord, handle, storage) = in_memory_estate();

    assert_eq!(
        coord.create_current_layout(&handle, token, NOW),
        Err(MigrationChainError::TokenForAnotherDatabase)
    );
    assert_nothing_created(&storage);
}

#[test]
fn g1_a_new_in_memory_database_takes_the_current_layout() {
    let (state, mut coord, handle, storage) = in_memory_estate();
    let EstateDatabaseState::New(token) = state else { panic!("a never-opened storage is new, got {state:?}") };
    let report = coord.create_current_layout(&handle, token, NOW).expect("create the current layout");
    assert!(report.grant_unreadable_ids.is_empty());
    assert_current_layout(&storage);
}

#[test]
fn g1_a_new_sqlite_database_takes_the_current_layout() {
    let scratch = ScratchDir::new("creation-entry-new");
    let (token, mut coord, handle, storage) = sqlite_estate(scratch.path());
    let token = token.expect("an absent path is new");
    coord.create_current_layout(&handle, token, NOW).expect("create the current layout");
    assert_current_layout(&storage);
}

#[test]
fn g1_a_zero_length_sqlite_file_takes_the_current_layout() {
    let scratch = ScratchDir::new("creation-entry-empty");
    std::fs::write(scratch.path().join(DB), b"").expect("zero-length file");
    let (token, mut coord, handle, storage) = sqlite_estate(scratch.path());
    let token = token.expect("a zero-length file is new (R-38)");
    coord.create_current_layout(&handle, token, NOW).expect("create the current layout");
    assert_current_layout(&storage);
}

// G2 ------------------------------------------------------------------------

fn assert_both_chains_refuse(coord: &mut EstateCoordinator, handle: &EstateHandle, storage: &Arc<dyn Storage>) {
    assert_eq!(
        coord.run_migration_chain(handle, NOW, default_ensemble()),
        Err(MigrationChainError::MigrationRequired { cause: MigrationRequiredCause::Unstamped }),
        "the online chain refuses an unstamped estate"
    );
    assert_nothing_created(storage);
    assert_eq!(
        coord.upgrade_estate(handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &crate::upgrade_queue::upgrade_queue(), NOW, default_ensemble()),
        Err(MigrationChainError::MigrationRequired { cause: MigrationRequiredCause::Unstamped }),
        "the offline chain refuses an unstamped estate"
    );
    assert_nothing_created(storage);
}

#[test]
fn g2_an_initialized_in_memory_database_without_a_stamp_is_refused_by_both_chains() {
    let (_, mut coord, handle, storage) = in_memory_estate();
    assert_both_chains_refuse(&mut coord, &handle, &storage);
}

#[test]
fn g2_an_initialized_sqlite_database_without_a_stamp_is_refused_by_both_chains() {
    let scratch = ScratchDir::new("creation-entry-initialized");
    let path = scratch.path().join(DB);
    drop(SqliteDrawerStore::from_path(&path.display().to_string(), NOW, None, 5.0).expect("initialize"));
    let (token, mut coord, handle, storage) = sqlite_estate(scratch.path());
    assert_eq!(token, None, "an initialized file is not new");
    assert_both_chains_refuse(&mut coord, &handle, &storage);
}

#[test]
fn migration_required_names_the_upgrade() {
    assert_eq!(
        MigrationChainError::MigrationRequired { cause: MigrationRequiredCause::Unstamped }.to_string(),
        "estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped"
    );
    assert_eq!(
        MigrationChainError::NotNewDatabase { found: EstateFormatVersion::V1_17 }.to_string(),
        "estate format 1.17 is already stamped; only a new database takes the current layout"
    );
    assert_eq!(
        MigrationChainError::TokenForAnotherDatabase.to_string(),
        "the new-database token was minted for another database"
    );
}

// G4 ------------------------------------------------------------------------

#[test]
fn g4_a_token_taken_before_a_stamp_cannot_be_spent_on_the_stamped_estate() {
    for stamp in [EstateFormatVersion::CURRENT, EstateFormatVersion::V1_17] {
        let (state, mut coord, handle, storage) = in_memory_estate();
        let EstateDatabaseState::New(token) = state else { panic!("new, got {state:?}") };
        EstateFormatStore::new(Arc::clone(&storage)).stamp(stamp, NOW).expect("another writer stamps it");
        assert_eq!(
            coord.create_current_layout(&handle, token, NOW),
            Err(MigrationChainError::NotNewDatabase { found: stamp })
        );
        assert_eq!(stamp_of(&storage), Some(stamp), "the stamp is unchanged");
        for schema in layout_after_the_store() {
            assert_eq!(registered(&storage, &schema), 0, "{} was not created", schema.kit_id);
        }
    }
}
