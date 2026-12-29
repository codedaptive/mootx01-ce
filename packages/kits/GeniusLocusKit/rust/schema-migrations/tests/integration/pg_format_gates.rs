//! Real PostgreSQL joins: GLK classifier, Locus drawer store, migration entries
//! and provisioning over PersistenceKit's exported fresh-database guard (S-528).
//! G1/G2 twin CreationEntryTests.swift; G3 twins EstateDatabaseClassifierTests.swift;
//! G5/G6 twin ProvisionCreationOnlyTests.swift. SQLite path-only G3 cases stay in
//! their existing tests. Rust's creation report has no Swift `migrated` field.
//! No model assets or elapsed-time criterion. Without PERSISTENCEKIT_PG_URL,
//! TestDatabase records a skip unless POSTGRES_TEST_REQUIRED demands a server.

#[path = "../upgrade_queue.rs"]
mod upgrade_queue;

use std::collections::BTreeMap;
use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use corpus_kit_providers::default_ensemble;
use genius_locus_kit::coordinator::{
    EstateKind, EstateLifetime, EstateProvisionParams, GeniusLocusKitError, SyncMode,
};
use genius_locus_kit::estate_database_classifier::{classify, EstateDatabaseState};
use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatStore, EstateFormatVersion, MigrationRequiredCause};
use genius_locus_kit::{EstateBackingStorage, EstateCoordinator, EstateHandle, NewEstateDatabase};
use genius_locus_kit_migrations::{MigrationChainError, MigrationChainExt};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_postgres::PostgresDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::dataset_store::DatasetSchema;
use persistence_kit::schema::ColumnDeclaration;
use persistence_kit::pg_test_support::TestDatabase;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::{PostgresStorage, SchemaLedgerVersion, Storage, TypedValue};
use uuid::Uuid;

const NOW: i64 = 1_790_400_000_000;
const LAYOUT: [&str; 6] = [
    "GeniusLocusKit",
    "GeniusLocusKitDerivations",
    "LocusKitFactDerivations",
    "CorpusKitWingLexicon",
    "LocusKitCanonicalFactValues",
    "GeniusLocusKitPreferredWorker",
];

fn storage(db: &TestDatabase) -> Arc<dyn Storage> {
    Arc::new(PostgresStorage::new(EstateConfiguration::new(
        Uuid::nil(),
        BackendConfiguration::Postgresql {
            connection_string: db.url().to_owned(),
            pool_size: 2,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 300.0,
        },
    )).expect("construct PostgreSQL storage"))
}

fn owner() -> OwnerCredentials {
    OwnerCredentials::new("pg-format-gates")
}

fn source(db: &TestDatabase) -> (NewEstateDatabase, Arc<dyn DrawerStore>, Arc<dyn Storage>) {
    let unopened = storage(db);
    assert!(unopened.has_no_tables().expect("fresh database catalog"));
    assert_eq!(unopened.schema_ledger_version_for("GLKEstateFormat").unwrap(), SchemaLedgerVersion::Absent);
    let state = classify(unopened.as_ref()).expect("classify before constructing a drawer store");
    let EstateDatabaseState::New(token) = state else { panic!("fresh PostgreSQL is new, got {state:?}") };
    assert!(unopened.has_no_tables().unwrap(), "classification creates no tables");
    unopened.close().expect("close classifier pool");
    let store: Arc<dyn DrawerStore> = Arc::new(
        PostgresDrawerStore::from_connection_string(db.url(), NOW, None).expect("real PostgreSQL drawer store"),
    );
    let opened = store.storage().expect("drawer store exposes its own PostgreSQL storage");
    (token, store, opened)
}

fn open(store: Arc<dyn DrawerStore>) -> (EstateCoordinator, EstateHandle) {
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(store, owner(), 0, 100).expect("open real PostgreSQL estate");
    (coordinator, handle)
}

fn stamp(storage: &Arc<dyn Storage>) -> Option<EstateFormatVersion> {
    EstateFormatStore::new(Arc::clone(storage)).read_if_present().expect("read persisted format stamp")
}

fn assert_no_layout_after_store(storage: &Arc<dyn Storage>) {
    assert_eq!(stamp(storage), None, "refusal must not write a format stamp");
    // Locus store construction/open can register the composite, not these five schemas.
    for kit in &LAYOUT[1..] {
        assert_eq!(storage.current_schema_version_for(kit).unwrap(), 0, "refusal registered {kit}");
    }
}

fn assert_no_provision_layout(storage: &Arc<dyn Storage>) {
    assert_no_layout_after_store(storage);
    for kit in ["GeniusLocusKit", "GeniusLocusKitPreferences"] {
        assert_eq!(storage.current_schema_version_for(kit).unwrap(), 0, "provision refusal registered {kit}");
    }
}

fn manifest(storage: &Arc<dyn Storage>) -> Vec<BTreeMap<String, TypedValue>> {
    storage.row_store().query("manifest", None, &[], None, None)
        .expect("read manifest rows").into_iter().map(|row| row.values).collect()
}

fn assert_same_manifest(before: &[BTreeMap<String, TypedValue>], storage: &Arc<dyn Storage>) {
    let after = manifest(storage);
    assert!(!before.is_empty(), "the manifest comparison is nonvacuous");
    assert_eq!(after.len(), before.len(), "manifest row count changed");
    // Manifest keys are unique; compare complete rows without relying on SQL row order.
    assert!(before.iter().all(|row| after.contains(row)), "manifest values changed");
}

fn params() -> EstateProvisionParams {
    EstateProvisionParams {
        estate_name: "PostgreSQL creation gate".to_owned(),
        kind: EstateKind::Glk,
        zoom_window_low: 1,
        zoom_window_high: 10,
        framework_profile: "KnowledgeWork".to_owned(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Ephemeral,
    }
}

#[test]
fn g1_new_postgresql_database_takes_current_layout() {
    let Some(db) = TestDatabase::from_env("g1_new_postgresql_database_takes_current_layout") else { return };
    let (token, store, storage) = source(&db);
    let (mut coordinator, handle) = open(store);
    let report = coordinator.create_current_layout(&handle, token, NOW).expect("create current layout");
    assert!(report.grant_unreadable_ids.is_empty(), "fresh creation has no historical grants");
    assert_eq!(stamp(&storage), Some(EstateFormatVersion::CURRENT));
    for kit in LAYOUT {
        assert!(storage.current_schema_version_for(kit).unwrap() > 0, "{kit} was not registered");
    }
    coordinator.close(&handle).expect("close admitted estate");
    storage.close().expect("close PostgreSQL pool");
    let reopened = self::storage(&db);
    assert_eq!(stamp(&reopened), Some(EstateFormatVersion::CURRENT), "stamp survives reopening");
    reopened.close().unwrap();
}

#[test]
fn g2_initialized_unstamped_postgresql_is_refused_by_both_chains() {
    let Some(db) = TestDatabase::from_env("g2_initialized_unstamped_postgresql_is_refused_by_both_chains") else { return };
    let (_, store, storage) = source(&db);
    let (mut coordinator, handle) = open(store);
    assert_eq!(classify(storage.as_ref()).unwrap(), EstateDatabaseState::MigrationRequired);
    assert_no_layout_after_store(&storage);
    let before = manifest(&storage);
    assert_eq!(coordinator.run_migration_chain(&handle, NOW, default_ensemble()), Err(MigrationChainError::MigrationRequired { cause: MigrationRequiredCause::Unstamped }));
    assert_no_layout_after_store(&storage);
    assert_same_manifest(&before, &storage);
    assert_eq!(coordinator.upgrade_estate(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &crate::upgrade_queue::upgrade_queue(), NOW, default_ensemble()), Err(MigrationChainError::MigrationRequired { cause: MigrationRequiredCause::Unstamped }));
    assert_no_layout_after_store(&storage);
    assert_same_manifest(&before, &storage);
    coordinator.close(&handle).unwrap();
    storage.close().unwrap();
}

#[test]
fn g3_postgresql_classifier_reads_new_unstamped_stamped_and_storage_error() {
    let Some(db) = TestDatabase::from_env("g3_postgresql_classifier_reads_new_unstamped_stamped_and_storage_error") else { return };
    let probe = storage(&db);
    assert!(matches!(classify(probe.as_ref()).unwrap(), EstateDatabaseState::New(_)));
    assert_eq!(probe.schema_ledger_version_for("GLKEstateFormat").unwrap(), SchemaLedgerVersion::Absent);
    assert!(probe.has_no_tables().unwrap(), "classification must not initialize a fresh database");
    let store = PostgresDrawerStore::from_connection_string(db.url(), NOW, None).unwrap();
    let initialized = store.storage().unwrap();
    assert_eq!(stamp(&initialized), None);
    assert_eq!(classify(probe.as_ref()).unwrap(), EstateDatabaseState::MigrationRequired);
    assert_eq!(stamp(&initialized), None, "classifying an unstamped estate must not stamp it");
    for version in [EstateFormatVersion::CURRENT, EstateFormatVersion::V1_17] {
        EstateFormatStore::new(Arc::clone(&initialized)).stamp(version, NOW).unwrap();
        assert_eq!(classify(probe.as_ref()).unwrap(), EstateDatabaseState::Stamped(version));
        assert_eq!(stamp(&initialized), Some(version));
    }
    probe.close().expect("close a real PostgreSQL pool before the failing read");
    assert!(matches!(classify(probe.as_ref()), Err(EstateFormatError::Storage(_))), "a closed pool is a storage error, never a new database");
    assert_eq!(stamp(&initialized), Some(EstateFormatVersion::V1_17), "failed classification changes no stamp");
    initialized.close().unwrap();

    // Dataset creation is real PostgreSQL DDL but does not initialize the kit ledger.
    let foreign_db = TestDatabase::from_env("g3_postgresql_foreign_table").expect("same live-server gate");
    let foreign = storage(&foreign_db);
    let dataset = Uuid::new_v4();
    foreign.dataset_store().unwrap().create_dataset(dataset, &DatasetSchema {
        columns: vec![ColumnDeclaration::text("body")],
        primary_key_column: None,
    }, &[]).unwrap();
    assert!(foreign.table_exists(&format!("ds_{}", dataset.simple())).unwrap());
    assert!(!foreign.has_no_tables().unwrap());
    assert_eq!(foreign.schema_ledger_version_for("GLKEstateFormat").unwrap(), SchemaLedgerVersion::Absent);
    assert_eq!(classify(foreign.as_ref()).unwrap(), EstateDatabaseState::NotAnEstate);
    assert_eq!(foreign.schema_ledger_version_for("GLKEstateFormat").unwrap(), SchemaLedgerVersion::Absent, "foreign classification must not create a ledger");
    assert!(foreign.table_exists(&format!("ds_{}", dataset.simple())).unwrap(), "foreign table preserved");
    foreign.close().unwrap();
}

#[test]
fn g5_postgresql_provision_refuses_initialized_unstamped_backing_without_writes() {
    let Some(source_db) = TestDatabase::from_env("g5_postgresql_source") else { return };
    let Some(backing_db) = TestDatabase::from_env("g5_postgresql_backing") else { return };
    let (token, store, source_storage) = source(&source_db);
    let (_, _backing_store, backing) = source(&backing_db);
    assert_eq!(classify(backing.as_ref()).unwrap(), EstateDatabaseState::MigrationRequired);
    let source_before = manifest(&source_storage);
    let backing_before = manifest(&backing);
    assert_no_provision_layout(&source_storage);
    assert_no_provision_layout(&backing);
    let mut coordinator = EstateCoordinator::new();
    let outcome = coordinator.provision(token, store, Arc::clone(&source_storage), Some(EstateBackingStorage { storage: Arc::clone(&backing), new_database: None }), owner(), params(), vec![EmbeddingModelConfig::Deterministic]);
    match outcome {
        Err(GeniusLocusKitError::UnderlyingEstateFailure { reason }) => assert_eq!(reason, "backing database is neither new nor current: MigrationRequired"),
        other => panic!("expected initialized-backing refusal, got {other:?}"),
    }
    assert!(coordinator.handles().is_empty(), "refusal admits no estate");
    assert_no_provision_layout(&source_storage);
    assert_no_provision_layout(&backing);
    assert_same_manifest(&source_before, &source_storage);
    assert_same_manifest(&backing_before, &backing);
    source_storage.close().unwrap();
    backing.close().unwrap();
}

#[test]
fn g6_postgresql_provision_stamps_new_source_and_distinct_backing_current() {
    let Some(source_db) = TestDatabase::from_env("g6_postgresql_source") else { return };
    let Some(backing_db) = TestDatabase::from_env("g6_postgresql_backing") else { return };
    let (token, store, source_storage) = source(&source_db);
    let backing = storage(&backing_db);
    assert!(matches!(classify(backing.as_ref()).unwrap(), EstateDatabaseState::New(_)));
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.provision(token, store, Arc::clone(&source_storage), Some(EstateBackingStorage { storage: Arc::clone(&backing), new_database: None }), owner(), params(), vec![EmbeddingModelConfig::Deterministic]).expect("provision with new PostgreSQL source and backing");
    assert_eq!(stamp(&source_storage), Some(EstateFormatVersion::CURRENT), "source stamp");
    assert_eq!(stamp(&backing), Some(EstateFormatVersion::CURRENT), "distinct backing stamp");
    assert_eq!(coordinator.handles(), vec![handle.clone()]);
    coordinator.close(&handle).unwrap();
    source_storage.close().unwrap();
    backing.close().unwrap();
    for db in [&source_db, &backing_db] {
        let reopened = storage(db);
        assert_eq!(stamp(&reopened), Some(EstateFormatVersion::CURRENT), "both stamps survive reopening");
        reopened.close().unwrap();
    }
}
