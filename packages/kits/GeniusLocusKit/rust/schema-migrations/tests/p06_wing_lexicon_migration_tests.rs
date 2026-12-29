#![cfg(feature = "migration-v1-11-to-v1-12")]
// codechi:test rit

use std::{collections::BTreeMap, sync::Arc};

use genius_locus_kit::{
    estate_format::{EstateFormatStore, EstateFormatVersion},
    EstateCoordinator,
};
use genius_locus_kit_migrations::{migrate_wing_lexicon, MigrationChainExt};
use locus_kit::{
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_sqlite::SqliteDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
    kg_fact::KGFact,
};
use persistence_kit::{Storage, TypedValue};

const NOW: i64 = 1_790_000_000_000;

// Per-test scratch directories removed on drop, pass or panic.
use crate::scratch;

/// A SQLite path in its own scratch directory; the directory, with the file's
/// `-wal` / `-shm` and every sibling the estate writes beside it, goes when
/// the value drops.
/// The last field is the guard: held for its drop, never read.
struct TempDb(String, #[allow(dead_code)] scratch::ScratchDir);
impl TempDb {
    fn new(label: &str) -> Self {
        let dir = scratch::ScratchDir::new(&format!("p06-wing-{label}"));
        Self(dir.file("estate.sqlite"), dir)
    }
}

fn table_exists(storage: &dyn Storage, table: &str) -> bool {
    storage.row_store().count(table, None).is_ok()
}

fn estate(label: &str) -> (TempDb, Arc<SqliteDrawerStore>, Arc<dyn Storage>, EstateCoordinator, genius_locus_kit::EstateHandle) {
    let db = TempDb::new(label);
    let store = Arc::new(SqliteDrawerStore::from_path(&db.0, NOW, None, 5.0).unwrap());
    let storage = store.storage().unwrap();
    if label == "upgrade" {
        storage.open(&genius_locus_kit::derivations::DerivationStore::schema_declaration()).unwrap();
        storage.open(&locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration()).unwrap();
        storage.open(&genius_locus_kit::hydration::historical_migration_schema(genius_locus_kit::hydration::pre_p06_composite_schema())).unwrap();
        EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::V1_11, NOW).unwrap();
    }
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(Arc::clone(&store) as Arc<dyn DrawerStore>,
        OwnerCredentials::new(format!("p06-{label}")), 0, 100).unwrap();
    (db, store, storage, coordinator, handle)
}

fn seed_source_and_p03_rows(store: &SqliteDrawerStore, storage: &dyn Storage,
                            coordinator: &EstateCoordinator, handle: &genius_locus_kit::EstateHandle) -> (String, String) {
    let mut frame = CaptureFrame::new("P06 retained source text", CaptureChannel::Typed,
        "p06-migration", LatticeAnchor::udc("000"), "p06-tests", "deterministic");
    frame.wing = Some("Engineering".into());
    let drawer = coordinator.capture(handle, frame, NOW).unwrap();
    let fact = KGFact::new("p06-preupgrade-fact".into(), "Dublin".into(), "capital-of".into(),
        "Ireland".into(), drawer.id.clone(), NOW);
    store.add_kg_fact(&fact).unwrap();

    storage.row_store().insert("derivation_results", BTreeMap::from([
        ("id".into(), TypedValue::Text("p06-preserved-derivation".into())),
        ("result_digest".into(), TypedValue::Text("result-digest".into())),
        ("work_key_digest".into(), TypedValue::Text("work-key-digest".into())),
        ("source_id".into(), TypedValue::Text(drawer.id.clone())),
        ("task_id".into(), TypedValue::Text("p03-task".into())),
        ("quality_profile_id".into(), TypedValue::Text("p03-quality".into())),
        ("outcome".into(), TypedValue::Text("complete".into())),
        ("created_at".into(), TypedValue::Int(NOW)),
        ("envelope".into(), TypedValue::Blob(vec![1, 2, 3])),
    ])).unwrap();
    storage.row_store().insert("fact_derivation_bindings", BTreeMap::from([
        ("id".into(), TypedValue::Text(fact.id.clone())),
        ("result_id".into(), TypedValue::Text("p06-preserved-derivation".into())),
        ("source_revision_digest".into(), TypedValue::Text("source-revision".into())),
        ("work_key_digest".into(), TypedValue::Text("work-key-digest".into())),
        ("content_kind".into(), TypedValue::Int(0)),
    ])).unwrap();
    (drawer.id, fact.id)
}

#[test]
fn fresh_creation_entry_installs_current_wing_payload_schema() {
    let db = TempDb::new("fresh");
    let new_database = genius_locus_kit::estate_database_classifier::sqlite_file(std::path::Path::new(&db.0))
        .unwrap()
        .expect("an absent path is a new database");
    let store = Arc::new(SqliteDrawerStore::from_path(&db.0, NOW, None, 5.0).unwrap());
    let storage = store.storage().unwrap();
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(Arc::clone(&store) as Arc<dyn DrawerStore>,
        OwnerCredentials::new("p06-fresh"), 0, 100).unwrap();
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), None);
    coordinator.create_current_layout(&handle, new_database, NOW).unwrap();
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(),
        Some(EstateFormatVersion::CURRENT));
    let payload = corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration();
    assert!(storage.current_schema_version_for(&payload.kit_id).unwrap() >= payload.version);
    assert!(table_exists(storage.as_ref(), "corpus_wing_lexicon_payload"));
}

#[test]
// slow: seed_source_and_p03_rows captures source text through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn v1_11_upgrade_preserves_source_fact_and_p03_data_then_retries() {
    let (_db, store, storage, coordinator, handle) = estate("upgrade");
    // Build the 1.11 layout before creating its source and P03 rows. Old GLK tables
    // are declared through the historical helper, as the production capsule does;
    // LocusKit tables stay on the current LocusKit declarations.
    storage.open(&genius_locus_kit::hydration::historical_migration_schema(genius_locus_kit::hydration::pre_p06_composite_schema())).unwrap();
    let (source_id, fact_id) = seed_source_and_p03_rows(store.as_ref(), storage.as_ref(), &coordinator, &handle);
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::V1_11, NOW).unwrap();
    assert!(!table_exists(storage.as_ref(), "corpus_wing_lexicon_payload"));

    migrate_wing_lexicon(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).unwrap();
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(),
        Some(EstateFormatVersion::V1_12));
    assert!(table_exists(storage.as_ref(), "corpus_wing_lexicon_payload"));
    let source = store.get_drawer(&source_id).unwrap().expect("retained source drawer");
    assert_eq!(source.content, "P06 retained source text");
    assert_eq!(storage.row_store().count("kg_facts", Some(&persistence_kit::StoragePredicate::Eq(
        persistence_kit::Column::new("kg_facts", "id"), TypedValue::Text(fact_id)))).unwrap(), 1);
    assert_eq!(storage.row_store().count("derivation_results", None).unwrap(), 1);
    assert_eq!(storage.row_store().count("fact_derivation_bindings", None).unwrap(), 1);

    migrate_wing_lexicon(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW + 1).unwrap();
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(),
        Some(EstateFormatVersion::V1_12));
    assert_eq!(storage.row_store().count("derivation_results", None).unwrap(), 1);
    assert_eq!(storage.row_store().count("fact_derivation_bindings", None).unwrap(), 1);
}
