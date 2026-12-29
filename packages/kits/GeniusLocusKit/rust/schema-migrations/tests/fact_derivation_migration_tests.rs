// codechi:test rit
//! P03 format/elevator coverage: current fresh layout, offline 1.10 upgrade,
//! preservation of legacy facts, retry behavior, and frozen reads before the
//! P03 tables exist.

use std::sync::Arc;

use corpus_kit_providers::default_ensemble;
use genius_locus_kit::{
    estate_format::{EstateFormatStore, EstateFormatVersion},
    EstateCoordinator,
};
use genius_locus_kit_migrations::{MigrationChainError, MigrationChainExt};
use locus_kit::{
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_sqlite::SqliteDrawerStore,
    estate::Estate,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
    kg_fact::KGFact,
};
use persistence_kit::Storage;

const NOW: i64 = 1_790_000_000_000;
const P03_TABLES: [&str; 4] = [
    "derivation_results",
    "derivation_result_parts",
    "derivation_acceptance",
    "fact_derivation_bindings",
];

// Per-test scratch directories removed on drop, pass or panic.
use crate::scratch;

/// A SQLite path in its own scratch directory; the directory, with the file's
/// `-wal` / `-shm` and every sibling the estate writes beside it, goes when
/// the value drops.
/// The last field is the guard: held for its drop, never read.
struct TempDb(String, #[allow(dead_code)] scratch::ScratchDir);

impl TempDb {
    fn new(label: &str) -> Self {
        let dir = scratch::ScratchDir::new(&format!("p03-{label}"));
        Self(dir.file("estate.sqlite"), dir)
    }
}

struct Fixture {
    _db: TempDb,
    store: Arc<SqliteDrawerStore>,
    storage: Arc<dyn Storage>,
    coord: EstateCoordinator,
    handle: genius_locus_kit::EstateHandle,
    /// The classifier's token, read before the store opened on the path.
    new_database: Option<genius_locus_kit::NewEstateDatabase>,
}

fn fixture(label: &str, stamp: Option<EstateFormatVersion>) -> Fixture {
    let db = TempDb::new(label);
    let new_database = genius_locus_kit::estate_database_classifier::sqlite_file(std::path::Path::new(&db.0))
        .expect("classify the estate path");
    let store = Arc::new(
        SqliteDrawerStore::from_path(&db.0, NOW, None, 5.0).expect("open SQLite Locus estate"),
    );
    let storage = store.storage().expect("shared estate storage");
    if let Some(version) = stamp {
        EstateFormatStore::new(Arc::clone(&storage))
            .stamp(version, NOW)
            .expect("stamp initial estate format");
    }
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(
            Arc::clone(&store) as Arc<dyn DrawerStore>,
            OwnerCredentials::new("p03-migration-owner"),
            0,
            100,
        )
        .expect("open estate coordinator");
    Fixture { _db: db, store, storage, coord, handle, new_database }
}

/// The estate file and its `-wal`, in that order. An absent `-wal` reads as
/// `None`, so a `-wal` that appears or disappears across a call is a
/// difference too. The `-shm` is left out: it is SQLite's WAL index, not
/// estate content, and any reader rewrites its read marks, so reading the
/// stamp alone changes it. SQLite rebuilds it from the `-wal` on open.
fn estate_bytes(path: &str) -> Vec<Option<Vec<u8>>> {
    ["", "-wal"]
        .iter()
        .map(|suffix| std::fs::read(format!("{path}{suffix}")).ok())
        .collect()
}

fn table_exists(storage: &dyn Storage, table: &str) -> bool {
    storage.row_store().count(table, None).is_ok()
}

fn assert_p03_tables(storage: &dyn Storage) {
    for table in P03_TABLES {
        assert!(table_exists(storage, table), "P03 migration must install {table}");
    }
}

#[test]
fn fresh_creation_entry_installs_current_p03_layout_without_historical_capsule() {
    let mut f = fixture("fresh", None);
    assert_eq!(EstateFormatStore::new(Arc::clone(&f.storage)).read_if_present().unwrap(), None);

    let new_database = f.new_database.expect("an absent path is a new database");
    f.coord
        .create_current_layout(&f.handle, new_database, NOW)
        .expect("fresh estate reaches current layout");

    assert_eq!(
        EstateFormatStore::new(Arc::clone(&f.storage)).read_if_present().unwrap(),
        Some(EstateFormatVersion::CURRENT),
    );
    assert_p03_tables(f.storage.as_ref());
}

#[test]
fn v1_10_requires_offline_upgrade_and_retry_preserves_manual_facts() {
    let mut f = fixture("upgrade", Some(EstateFormatVersion::V1_10));
    let legacy = KGFact::new(
        "p03-rust-legacy-manual".into(),
        "Dublin".into(),
        "capital-of".into(),
        "Ireland".into(),
        String::new(),
        NOW,
    );
    f.store.add_kg_fact(&legacy).expect("write pre-upgrade manual fact");

    // The chain reads the stamp and refuses before any write: the refused
    // estate is byte for byte what it was before the call.
    let before = estate_bytes(&f._db.0);
    assert_eq!(
        f.coord.run_migration_chain(&f.handle, NOW, default_ensemble()),
        Err(MigrationChainError::MigrationRequired { cause: genius_locus_kit::estate_format::MigrationRequiredCause::FormatStamp {
            stored: EstateFormatVersion::V1_10, required: EstateFormatVersion::CURRENT,
        } }),
    );
    for (suffix, (after, before)) in ["", "-wal"].iter().zip(estate_bytes(&f._db.0).iter().zip(before.iter())) {
        assert!(after == before, "estate.sqlite{suffix} changed although the online chain refused the 1.10 estate");
    }
    assert_eq!(
        EstateFormatStore::new(Arc::clone(&f.storage)).read_if_present().unwrap(),
        Some(EstateFormatVersion::V1_10),
        "online refusal leaves the previous stamp intact",
    );

    f.coord
        .upgrade_estate(&f.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &crate::upgrade_queue::upgrade_queue(), NOW, default_ensemble())
        .expect("offline 1.10 to 1.11 migration");
    assert_eq!(
        EstateFormatStore::new(Arc::clone(&f.storage)).read_if_present().unwrap(),
        Some(EstateFormatVersion::CURRENT),
        "the 1.11 format stamp follows successful P03 schema validation",
    );
    assert_p03_tables(f.storage.as_ref());
    assert!(
        f.store.all_kg_facts().unwrap().iter().any(|fact| fact.id == legacy.id),
        "the schema upgrade preserves the legacy manual fact",
    );

    f.coord
        .upgrade_estate(&f.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &crate::upgrade_queue::upgrade_queue(), NOW + 1, default_ensemble())
        .expect("retry on the current estate is idempotent");
    assert_eq!(
        EstateFormatStore::new(Arc::clone(&f.storage)).read_if_present().unwrap(),
        Some(EstateFormatVersion::CURRENT),
    );
    assert_p03_tables(f.storage.as_ref());
    assert_eq!(
        f.store.all_kg_facts().unwrap().iter().filter(|fact| fact.id == legacy.id).count(),
        1,
    );
}

#[test]
fn frozen_legacy_storage_remains_readable_without_acceptance() {
    let db = TempDb::new("frozen-legacy");
    let store = Arc::new(
        SqliteDrawerStore::from_path(&db.0, NOW, None, 5.0).expect("open pre-P03 SQLite estate"),
    );
    let owner = OwnerCredentials::new("p03-frozen-owner");
    let mutable = Estate::open_with_policy(
        Arc::clone(&store) as Arc<dyn DrawerStore>, owner.clone(), locus_kit::IdentityPosture::Off, false,
    ).expect("mutable Locus open establishes the legacy estate");
    let legacy = KGFact::new(
        "p03-rust-frozen-legacy".into(),
        "Paris".into(),
        "capital-of".into(),
        "France".into(),
        String::new(),
        NOW,
    );
    store.add_kg_fact(&legacy).expect("write legacy fact");
    let source = mutable.capture(CaptureFrame::new(
        "A real source for extraction.", CaptureChannel::Typed, "facts",
        LatticeAnchor::udc("0"), "test", "test-v1",
    ), NOW).expect("capture source");
    assert!(source.is_fact_extraction_source());
    drop(mutable);

    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open_with_policy(
        Arc::clone(&store) as Arc<dyn DrawerStore>, owner, 0, 100, false, true,
    ).expect("frozen read-only open must not require P03 schema");
    let estate = coordinator.estate_for(&handle).unwrap();
    assert!(estate.all_kg_facts().unwrap().iter().any(|fact| fact.id == legacy.id));
    assert!(estate.get_drawer(&source.id).unwrap().unwrap().is_fact_extraction_source());
    assert!(coordinator.accepted_fact_derivation(&handle, &source.id).unwrap().is_none());
    for table in P03_TABLES {
        assert!(!table_exists(store.storage().as_deref().unwrap(), table),
            "the pre-P03 frozen estate must not acquire {table}");
    }
}
