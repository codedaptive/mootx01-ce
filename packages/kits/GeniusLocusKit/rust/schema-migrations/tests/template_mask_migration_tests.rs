#![cfg(feature = "migration-v1-14-to-v1-15")]
// codechi:test rit
//! The 1.14 → 1.15 template-mask capsule (ADR-037). Twin of Swift
//! `TemplateMaskMigrationTests`.
#[path = "open_historical_layout.rs"]
mod fixture;

use std::{collections::BTreeMap, sync::Arc};
use genius_locus_kit::{estate_format::{EstateFormatStore, EstateFormatVersion}, hydration::*};
use genius_locus_kit_migrations::{migrate_template_mask, TemplateMaskMigrationError};
use persistence_kit::{BackendConfiguration, Column, ColumnType, EstateConfiguration, SqliteStorage, Storage, StoragePredicate, TypedValue};

const NOW: i64 = 1_790_200_000_000;

// Per-test scratch directories removed on drop, pass or panic.
use crate::scratch;

/// A SQLite path in its own scratch directory; the directory, with the file's
/// `-wal` / `-shm` and every sibling the estate writes beside it, goes when
/// the value drops.
/// The last field is the guard: held for its drop, never read.
struct TempDb(std::path::PathBuf, #[allow(dead_code)] scratch::ScratchDir);
impl TempDb {
    fn new() -> Self { let dir = scratch::ScratchDir::new("template-mask-migration"); Self(dir.join("estate.sqlite"), dir) }
}

/// A format-1.14 estate: LocusKit ledger at `locus_version` (21 is format 1.14's own) and the frozen 1.14 composite,
/// with one fact written before the template mask existed.
fn historical(stamp: EstateFormatVersion, locus_version: i32) -> (TempDb, Arc<dyn Storage>) {
    let db = TempDb::new();
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: db.0.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 })).unwrap());
    let frozen = pre_template_mask_composite_schema();
    let mut locus = locus_kit::schema::schema();
    locus.version = locus_version;
    locus.migrations.clear();
    locus.tables = frozen.tables.iter().filter(|table| locus.tables.iter().any(|owned| owned.name == table.name)).cloned().collect();
    storage.open(&locus).unwrap();
    fixture::open_historical_layout(storage.as_ref(), &frozen);
    EstateFormatStore::new(Arc::clone(&storage)).stamp(stamp, NOW).unwrap();
    let table = frozen.tables.iter().find(|t| t.name == "kg_facts").unwrap();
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
    for (key, value) in [("id", "legacy"), ("subject", "kept"), ("predicate", "is"), ("object", "unchanged")] {
        values.insert(key.into(), TypedValue::Text(value.into()));
    }
    storage.row_store().insert("kg_facts", values).unwrap();
    (db, storage)
}

fn legacy_row(storage: &dyn Storage) -> BTreeMap<String, TypedValue> {
    storage.row_store().query("kg_facts", Some(&StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text("legacy".into()))),
        &[], Some(1), None).unwrap().remove(0).values
}

#[test]
fn historical_composites_exclude_the_template_mask() {
    let current = replication_schema();
    let frozen = pre_template_mask_composite_schema();
    assert_eq!(frozen.version, pre_quality_rank_composite_schema().version - 1);
    for schema in [frozen, pre_p14_composite_schema(), pre_p11_composite_schema(), pre_p06_composite_schema(), pre_p03_composite_schema()] {
        let kg_facts = schema.tables.iter().find(|t| t.name == "kg_facts").unwrap();
        assert!(kg_facts.columns.iter().all(|c| c.name != "template_bitmap"), "{}", schema.version);
    }
    assert!(current.tables.iter().find(|t| t.name == "kg_facts").unwrap().columns.iter().any(|c| c.name == "template_bitmap"));
}

#[test]
fn a_format_1_14_estate_gains_the_mask_at_zero_and_stamps_1_15_once() {
    let (_db, storage) = historical(EstateFormatVersion::V1_14, 21);
    let before = legacy_row(storage.as_ref());
    assert!(!before.contains_key("template_bitmap"));
    migrate_template_mask(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).unwrap();
    let reopened: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: _db.0.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 })).unwrap());
    reopened.open_existing(&pre_quality_rank_composite_schema()).unwrap();
    assert_eq!(reopened.current_schema_version_for("GeniusLocusKit").unwrap(), pre_quality_rank_composite_schema().version);
    let after = legacy_row(reopened.as_ref());
    assert!(matches!(after.get("template_bitmap"), Some(TypedValue::Bitmap(0)) | Some(TypedValue::Int(0))));
    for (key, value) in before { assert_eq!(after.get(&key), Some(&value), "{key}"); }
    assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 22);
    assert_eq!(storage.current_schema_version_for("GeniusLocusKit").unwrap(), pre_quality_rank_composite_schema().version);
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_15));
    migrate_template_mask(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW + 1).unwrap();
    assert_eq!(storage.row_store().count("kg_facts", None).unwrap(), 1);
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_15));
}

#[test]
fn template_mask_preserves_a_newer_composite_ledger() {
    let (_db, storage) = historical(EstateFormatVersion::V1_14, 21);
    let token = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
    let newer = persistence_kit::SchemaDeclaration::new("GeniusLocusKit", 59, vec![]);
    persistence_kit_schema_migrations::migrate_schema(storage.as_ref(), &newer, Some(&token)).unwrap();
    migrate_template_mask(Arc::clone(&storage), Some(&token), NOW).unwrap();
    assert_eq!(storage.current_schema_version_for("GeniusLocusKit").unwrap(), 59);
    assert_eq!(EstateFormatStore::new(storage).read_if_present().unwrap(), Some(EstateFormatVersion::V1_15));
}

#[test]
fn any_other_stamp_is_refused_without_change() {
    let (_db, storage) = historical(EstateFormatVersion::V1_13, 21);
    assert_eq!(migrate_template_mask(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW),
        Err(TemplateMaskMigrationError::UnsupportedFormat(Some(EstateFormatVersion::V1_13))));
    assert!(!legacy_row(storage.as_ref()).contains_key("template_bitmap"));
    assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 21);
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_13));
}

/// Format 1.14 carries LocusKit schema 21: a 1.14 stamp over an older LocusKit is refused, and neither ledger moves. At 21 the capsule climbs to 22.
#[test]
fn locus_layout_floor() {
    let refused = Err(TemplateMaskMigrationError::UnsupportedFormat(Some(EstateFormatVersion::V1_14)));
    for (stored, outcome, reached, stamp) in [
        (10, refused.clone(), 10, EstateFormatVersion::V1_14),
        (20, refused.clone(), 20, EstateFormatVersion::V1_14),
        (21, Ok(()), 22, EstateFormatVersion::V1_15),
    ] {
        let (_db, storage) = historical(EstateFormatVersion::V1_14, stored);
        let ran = migrate_template_mask(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW);
        assert_eq!(ran, outcome, "LocusKit {stored}");
        assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), reached, "LocusKit {stored}");
        assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(stamp), "LocusKit {stored}");
    }
}
