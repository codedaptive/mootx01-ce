#![cfg(feature = "migration-v1-13-to-v1-14")]
// codechi:test rit
#[path = "open_historical_layout.rs"]
mod fixture;

use std::{collections::BTreeMap, sync::Arc};
use genius_locus_kit::{derivations::*, estate_format::{EstateFormatStore, EstateFormatVersion}, hydration::*};
use genius_locus_kit_migrations::{migrate_derivation_coordination, DerivationCoordinationMigrationError};
use locus_kit_schema_migrations::upgrade_locus_kit_schema;
use persistence_kit::{inmemory::InMemoryStorage, BackendConfiguration, Column, ColumnType, EstateConfiguration, SqliteStorage, Storage, StoragePredicate, TypedValue};
const NOW: i64 = 1_790_100_000_000;
// Per-test scratch directories removed on drop, pass or panic.
use crate::scratch;

/// A SQLite path in its own scratch directory; the directory, with the file's
/// `-wal` / `-shm` and every sibling the estate writes beside it, goes when
/// the value drops.
/// The last field is the guard: held for its drop, never read.
struct TempDb(std::path::PathBuf, #[allow(dead_code)] scratch::ScratchDir);
impl TempDb {
    fn new() -> Self { let dir = scratch::ScratchDir::new("p14-migration"); Self(dir.join("estate.sqlite"), dir) }
}
fn historical() -> (TempDb, Arc<dyn Storage>) {
    let db = TempDb::new();
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: db.0.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 })).unwrap());
    let frozen = pre_p14_composite_schema();
    let mut locus = locus_kit::schema::schema();
    locus.version = 20;
    locus.migrations.clear();
    locus.tables = frozen.tables.iter().filter(|table| locus.tables.iter().any(|owned| owned.name == table.name)).cloned().collect();
    storage.open(&locus).unwrap();
    fixture::open_historical_layout(storage.as_ref(), &frozen);
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::V1_13, NOW).unwrap();
    (db, storage)
}
fn historical_in_memory(composite_version: i32, locus_version: i32) -> Arc<dyn Storage> {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    let mut frozen = pre_p14_composite_schema();
    let mut locus = locus_kit::schema::schema();
    locus.version = locus_version;
    locus.migrations.clear();
    locus.tables = frozen.tables.iter().filter(|table| locus.tables.iter().any(|owned| owned.name == table.name)).cloned().collect();
    storage.open(&locus).unwrap();
    frozen.version = composite_version;
    fixture::open_historical_layout(storage.as_ref(), &frozen);
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::V1_13, NOW).unwrap();
    storage
}
fn equals(id: &str) -> StoragePredicate { StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(id.into())) }
fn fact(id: &str, source: &str, storage: &dyn Storage) {
    let schema = pre_p14_composite_schema();
    let table = schema.tables.iter().find(|t| t.name == "kg_facts").unwrap();
    let mut values = BTreeMap::new();
    for column in &table.columns {
        let value = if column.nullable { TypedValue::Null } else if let Some(v) = &column.default_value { v.clone() } else {
            match column.column_type {
                ColumnType::Text => TypedValue::Text(String::new()),
                ColumnType::Int => TypedValue::Int(0),
                ColumnType::Bitmap => TypedValue::Bitmap(0),
                ColumnType::Timestamp => TypedValue::Timestamp(NOW),
                ColumnType::Float => TypedValue::Float(0.0),
                other => panic!("unexpected required fact column {other:?}"),
            }
        };
        values.insert(column.name.clone(), value);
    }
    for (key, value) in [("id", id), ("subject", "kept"), ("predicate", "is"), ("object", "unchanged"),
                         ("sourceDrawerID", source), ("sourceDigest", "source-digest")] { values.insert(key.into(), TypedValue::Text(value.into())); }
    storage.row_store().insert("kg_facts", values).unwrap();
}
fn bind(id: &str, source: &str, storage: Arc<dyn Storage>) -> String {
    let revision = SourceRevision::new("estate", source, "source-digest", "content-kind:0");
    let work = WorkKey::new(revision.clone(), "facts", "recipe", "catalog", "policy");
    let result = DerivationResult::new(work.clone(), "device", "package", "provider", "quality", DerivationOutcome::CompleteEmpty,
        DerivationCoverage::new(vec!["shape".into()], BTreeMap::new(), vec![], true, None), vec![], 1).unwrap();
    DerivationStore::new(Arc::clone(&storage)).stage(&result).unwrap();
    storage.row_store().insert("fact_derivation_bindings", BTreeMap::from([
        ("id".into(), TypedValue::Text(id.into())), ("result_id".into(), TypedValue::Text(result.result_id.clone())),
        ("work_key_digest".into(), TypedValue::Text(work.digest().unwrap())),
        ("source_revision_digest".into(), TypedValue::Text(revision.digest().unwrap())), ("content_kind".into(), TypedValue::Int(0)),
    ])).unwrap();
    result.result_id
}
fn fact_row(id: &str, storage: &dyn Storage) -> BTreeMap<String, TypedValue> {
    storage.row_store().query("kg_facts", Some(&equals(id)), &[], Some(1), None).unwrap().remove(0).values
}
#[test]
fn recorded_composite_ledger_51_upgrades_from_1_13() {
    let storage = historical_in_memory(51, 20);
    fact("legacy", "", storage.as_ref());
    let r = migrate_derivation_coordination(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW);
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_14));
    assert_eq!(storage.current_schema_version_for("GeniusLocusKit").unwrap(), composite_schema().version);
    let row = fact_row("legacy", storage.as_ref());
    assert_eq!(row.get("subject"), Some(&TypedValue::Text("kept".into())));
    assert!(matches!(row.get("derivation_result_id"), None | Some(TypedValue::Null)), "{row:?}");
}

#[test]
fn recorded_composite_ledger_live_upgrades_from_1_13() {
    let storage = historical_in_memory(pre_p14_composite_schema().version, 20);
    fact("legacy", "", storage.as_ref());
    let r = migrate_derivation_coordination(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW);
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_14));
    assert_eq!(storage.current_schema_version_for("GeniusLocusKit").unwrap(), composite_schema().version);
    let row = fact_row("legacy", storage.as_ref());
    assert_eq!(row.get("subject"), Some(&TypedValue::Text("kept".into())));
    assert!(matches!(row.get("derivation_result_id"), None | Some(TypedValue::Null)), "{row:?}");
}

#[test]
fn recorded_composite_ledger_absent_refuses_from_1_13() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    let mut probe = pre_p14_composite_schema();
    let mut locus = locus_kit::schema::schema();
    locus.version = 20;
    locus.migrations.clear();
    locus.tables = probe.tables.iter().filter(|table| locus.tables.iter().any(|owned| owned.name == table.name)).cloned().collect();
    storage.open(&locus).unwrap();
    probe.kit_id = "Probe1_13CompositeTables".into();
    probe.version = 1;
    fixture::open_historical_layout(storage.as_ref(), &probe);
    assert_eq!(storage.current_schema_version_for("GeniusLocusKit").unwrap(), 0);
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::V1_13, NOW).unwrap();
    let r = migrate_derivation_coordination(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW);
    assert!(matches!(&r, Err(e) if format!("{e:?}").contains("frozen schema requires migration")), "{r:?}");
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_13));
}

#[test]
fn historical_layouts_exclude_future_columns_and_tables() {
    for schema in [pre_p03_composite_schema(), pre_p06_composite_schema(), pre_p11_composite_schema(), pre_p14_composite_schema()] {
        assert!(!schema.tables.iter().any(|t| t.name == "derivation_work_claims" || t.name == "model_provider_registrations"));
        assert!(!schema.tables.iter().find(|t| t.name == "kg_facts").unwrap().columns.iter().any(|c| c.name == "derivation_result_id"));
        let runtime = historical_migration_schema(schema.clone());
        assert_eq!((&runtime.kit_id, runtime.version), (&schema.kit_id, schema.version));
        assert!(runtime.tables.is_empty());
        assert!(runtime.indices.is_empty());
        assert!(runtime.migrations.is_empty());
    }
}
#[test]
fn actual_1_13_layout_preserves_legacy_and_backfills_verified_binding_idempotently() {
    let (_db, storage) = historical();
    fact("legacy", "", storage.as_ref()); fact("bound", "source", storage.as_ref());
    let result = bind("bound", "source", Arc::clone(&storage));
    storage.row_store().insert("corpus_wing_lexicon_payload", BTreeMap::from([
        ("model_id".into(), TypedValue::Text("model".into())), ("generation".into(), TypedValue::Text("generation".into())),
        ("term".into(), TypedValue::Text("term".into())), ("payload".into(), TypedValue::Blob(vec![4, 5, 6])),
    ])).unwrap();
    storage.row_store().insert("kg_fact_canonical_values", BTreeMap::from([
        ("fact_id".into(), TypedValue::Text("legacy".into())), ("catalog_id".into(), TypedValue::Text("catalog".into())),
        ("shape_id".into(), TypedValue::Text("shape".into())), ("value_type".into(), TypedValue::Text("string".into())),
        ("normalized_value".into(), TypedValue::Text("kept".into())), ("payload_version".into(), TypedValue::Int(1)),
        ("canonical_payload".into(), TypedValue::Json(b"{}".to_vec())),
    ])).unwrap();
    let before = fact_row("legacy", storage.as_ref());
    assert!(!before.contains_key("derivation_result_id"));
    migrate_derivation_coordination(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).unwrap();
    let legacy = fact_row("legacy", storage.as_ref());
    assert_eq!(legacy.get("derivation_result_id"), Some(&TypedValue::Null));
    for (key, value) in before { assert_eq!(legacy.get(&key), Some(&value)); }
    assert_eq!(fact_row("bound", storage.as_ref()).get("derivation_result_id"), Some(&TypedValue::Text(result.clone())));
    for table in ["derivation_work_claims", "model_provider_registrations"] { assert_eq!(storage.row_store().count(table, None).unwrap(), 0); }
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_14));
    migrate_derivation_coordination(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW + 1).unwrap();
    assert_eq!(storage.row_store().count("kg_facts", None).unwrap(), 2);
    let payload = storage.row_store().query("corpus_wing_lexicon_payload", None, &[], Some(1), None).unwrap();
    assert_eq!(payload[0].get("payload"), Some(&TypedValue::Blob(vec![4, 5, 6])));
    let canonical = storage.row_store().query("kg_fact_canonical_values", None, &[], Some(1), None).unwrap();
    assert_eq!(canonical[0].get("normalized_value"), Some(&TypedValue::Text("kept".into())));
    for table in ["derivation_results", "fact_derivation_bindings"] { assert_eq!(storage.row_store().count(table, None).unwrap(), 1); }
    assert_eq!(fact_row("bound", storage.as_ref()).get("derivation_result_id"), Some(&TypedValue::Text(result)));
}
/// The marker block writes through its own handle (PERSISTENCEKIT_SPEC B-2a),
/// so its markers are in the block's transaction on every backend.
/// `BlockHandleOnlyStorage` refuses a write through the storage's outer row
/// store while the block is open. Twin of Swift `markerBlockUsesItsHandle`.
#[test]
fn marker_block_writes_through_its_own_handle() {
    let (_db, storage) = historical();
    fact("bound", "source", storage.as_ref());
    let result = bind("bound", "source", Arc::clone(&storage));
    let wrapped: Arc<dyn Storage> =
        Arc::new(persistence_kit::test_support::BlockHandleOnlyStorage::new(Arc::clone(&storage)));
    migrate_derivation_coordination(wrapped, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).unwrap();
    assert_eq!(fact_row("bound", storage.as_ref()).get("derivation_result_id"), Some(&TypedValue::Text(result)));
}

#[test]
fn inconsistent_source_and_conflicting_retry_marker_refuse_without_stamp() {
    for conflict in [false, true] {
        let (_db, storage) = historical(); fact("bound", "source", storage.as_ref());
        bind("bound", if conflict { "source" } else { "other-source" }, Arc::clone(&storage));
        if conflict {
            let token = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
            upgrade_locus_kit_schema(storage.as_ref(), Some(&token), &|_: &str| uuid::Uuid::nil(), 21).unwrap();
            storage.row_store().update("kg_facts", BTreeMap::from([("derivation_result_id".into(), TypedValue::Text("other-result".into()))]), &equals("bound")).unwrap();
        }
        assert!(migrate_derivation_coordination(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).is_err());
        assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_13));
        assert_eq!(fact_row("bound", storage.as_ref()).get("derivation_result_id"), Some(&if conflict { TypedValue::Text("other-result".into()) } else { TypedValue::Null }));
    }
}

/// Format 1.13 carries LocusKit schema 20: a 1.13 stamp over an older LocusKit is refused, and neither ledger moves. At 20 the capsule climbs to 21.
#[test]
fn locus_layout_floor() {
    let refused = Err(DerivationCoordinationMigrationError::UnsupportedFormat(Some(EstateFormatVersion::V1_13)));
    for (stored, outcome, reached, stamp) in [
        (10, refused.clone(), 10, EstateFormatVersion::V1_13),
        (19, refused.clone(), 19, EstateFormatVersion::V1_13),
        (20, Ok(()), 21, EstateFormatVersion::V1_14),
    ] {
        let storage = historical_in_memory(pre_p14_composite_schema().version, stored);
        let ran = migrate_derivation_coordination(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW);
        assert_eq!(ran, outcome, "LocusKit {stored}");
        assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), reached, "LocusKit {stored}");
        assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(stamp), "LocusKit {stored}");
    }
}

#[cfg(all(feature = "migration-v1-10-to-v1-11", feature = "migration-v1-11-to-v1-12", feature = "migration-v1-12-to-v1-13"))]
#[test]
fn schema47_prepares_after_locus_kit_schema_upgrade() {
    use genius_locus_kit::EstateCoordinator;
    use genius_locus_kit_migrations::MigrationChainExt;
    use locus_kit::{drawer_store::DrawerStore, drawer_store_sqlite::SqliteDrawerStore, estate_types::OwnerCredentials};
    let db = TempDb::new();
    let configuration = EstateConfiguration::new(uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: db.0.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 });
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(configuration.clone()).unwrap());
    let frozen = pre_p03_composite_schema();
    let mut locus = locus_kit::schema::schema();
    locus.version = 20;
    locus.migrations.clear();
    locus.tables = frozen.tables.iter().filter(|table| locus.tables.iter().any(|owned| owned.name == table.name)).cloned().collect();
    storage.open(&locus).unwrap();
    let names: std::collections::BTreeSet<_> = frozen.tables.iter().map(|table| &table.name).collect();
    for component in component_schemas() {
        if component.kit_id != locus.kit_id
            && (component.tables.is_empty() || component.tables.iter().any(|table| names.contains(&table.name)))
        {
            storage.open(&component).unwrap();
        }
    }
    let mut old = historical_migration_schema(frozen);
    old.version = 47;
    storage.open(&old).unwrap();
    fact("old47-unbound", "", storage.as_ref());
    let before = fact_row("old47-unbound", storage.as_ref());
    assert!(!before.contains_key("derivation_result_id"));
    assert_eq!(storage.current_schema_version_for("GeniusLocusKit").unwrap(), 47);
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::V1_10, NOW).unwrap();
    let report = upgrade_locus_kit_schema(storage.as_ref(), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()),
        &|_: &str| uuid::Uuid::nil(), locus_kit::schema::SCHEMA_VERSION).unwrap();
    assert_eq!((report.stored_version, report.reached_version), (20, 25));
    storage.close().unwrap();
    drop(storage);

    let store = Arc::new(SqliteDrawerStore::from_path(&db.0.to_string_lossy(), NOW, None, 5.0).unwrap());
    let storage = store.storage().unwrap();
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(Arc::clone(&store) as Arc<dyn DrawerStore>,
        OwnerCredentials::new("old47-offline-upgrade"), 0, 100).unwrap();
    assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), locus_kit::schema::schema().version);
    coordinator.upgrade_estate(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &crate::upgrade_queue::upgrade_queue(), NOW, vec![corpus_kit::EmbeddingModelConfig::Deterministic]).unwrap();
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(EstateFormatVersion::CURRENT));
    assert_eq!(storage.current_schema_version_for("GeniusLocusKit").unwrap(), composite_schema().version);
    let after = fact_row("old47-unbound", storage.as_ref());
    assert_eq!(after.get("derivation_result_id"), Some(&TypedValue::Null));
    for (key, value) in before { assert_eq!(after.get(&key), Some(&value)); }
    for table in replication_schema().tables { storage.row_store().count(&table.name, None).unwrap(); }
    coordinator.upgrade_estate(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &crate::upgrade_queue::upgrade_queue(), NOW + 1, vec![corpus_kit::EmbeddingModelConfig::Deterministic]).unwrap();
    assert_eq!(storage.row_store().count("kg_facts", None).unwrap(), 1);
    storage.close().unwrap();
    drop(coordinator);
    drop(store);
    drop(storage);
    let reopened = SqliteStorage::new(configuration).unwrap();
    reopened.open_existing(&locus_kit::schema::schema()).unwrap();
    assert_eq!(fact_row("old47-unbound", &reopened).get("derivation_result_id"), Some(&TypedValue::Null));
    reopened.close().unwrap();
}
