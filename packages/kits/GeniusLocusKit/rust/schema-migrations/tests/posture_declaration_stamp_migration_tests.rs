#![cfg(feature = "migration-v1-18-to-v1-19")]
// codechi:test rit
//! The 1.18 → 1.19 posture-declaration stamp hop, called directly. The hop is
//! stamp-only: a 1.18 stamp becomes 1.19 and nothing else is written; a 1.19
//! stamp is a no-op; any other stamp, or none, is refused before any write.
//! The chain-level gates live in `posture_declaration_stamp_chain_tests`.
use std::sync::Arc;

use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit_migrations::{
    migrate_posture_declaration_stamp, PostureDeclarationStampMigrationError,
    PostureDeclarationStampMigrationReport,
};
use persistence_kit::{Storage, TypedValue};

const NOW: i64 = 1_790_600_000_000;

fn in_memory_storage() -> Arc<dyn Storage> {
    Arc::new(persistence_kit::inmemory::InMemoryStorage::with_estate(uuid::Uuid::new_v4()))
}

fn format_store(storage: &Arc<dyn Storage>) -> EstateFormatStore {
    EstateFormatStore::new(Arc::clone(storage))
}

/// A table outside the format stamp table, with one row, so "nothing else is
/// written" is checked against a row the hop could disturb.
fn seed_other_row(storage: &Arc<dyn Storage>) {
    use persistence_kit::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
    storage
        .migrate(&SchemaDeclaration::new(
            "PostureStampHopFixture",
            1,
            vec![TableDeclaration::new(
                "posture_stamp_hop_fixture",
                vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("value")],
                vec!["id".to_string()],
            )],
        ))
        .unwrap();
    storage
        .row_store()
        .insert(
            "posture_stamp_hop_fixture",
            std::collections::BTreeMap::from([
                ("id".to_string(), TypedValue::Text("row-1".into())),
                ("value".to_string(), TypedValue::Text("unchanged".into())),
            ]),
        )
        .unwrap();
}

fn table_rows(storage: &Arc<dyn Storage>, table: &str) -> Vec<String> {
    let mut rows: Vec<String> = storage
        .row_store()
        .query(table, None, &[], None, None)
        .unwrap()
        .iter()
        .map(|row| format!("{row:?}"))
        .collect();
    rows.sort();
    rows
}

fn other_rows(storage: &Arc<dyn Storage>) -> Vec<String> {
    table_rows(storage, "posture_stamp_hop_fixture")
}

/// The raw rows of the format stamp table, `updated_at` included: a stamp
/// rewrite at a later instant changes this text, so equality proves no write.
fn stamp_rows(storage: &Arc<dyn Storage>) -> Vec<String> {
    table_rows(storage, "glk_estate_format")
}

#[test]
fn a_1_19_stamp_is_a_no_op_and_writes_nothing() {
    let storage = in_memory_storage();
    seed_other_row(&storage);
    format_store(&storage).stamp(EstateFormatVersion::V1_19, NOW).unwrap();
    let rows_before = other_rows(&storage);
    let stamp_before = stamp_rows(&storage);
    let report = migrate_posture_declaration_stamp(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW + 60_000).unwrap();
    assert_eq!(report, PostureDeclarationStampMigrationReport { stamped: false });
    assert_eq!(format_store(&storage).read_if_present().unwrap(), Some(EstateFormatVersion::V1_19));
    assert_eq!(stamp_rows(&storage), stamp_before, "the stamp row is not rewritten");
    assert_eq!(other_rows(&storage), rows_before);
}

#[test]
fn a_1_18_stamp_is_stamped_1_19_and_no_other_row_changes() {
    let storage = in_memory_storage();
    seed_other_row(&storage);
    format_store(&storage).stamp(EstateFormatVersion::V1_18, NOW).unwrap();
    let rows_before = other_rows(&storage);
    let report = migrate_posture_declaration_stamp(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW + 60_000).unwrap();
    assert_eq!(report, PostureDeclarationStampMigrationReport { stamped: true });
    assert_eq!(format_store(&storage).read_if_present().unwrap(), Some(EstateFormatVersion::V1_19));
    assert_eq!(other_rows(&storage), rows_before, "the hop writes only the format stamp");

    let again = migrate_posture_declaration_stamp(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW + 120_000).unwrap();
    assert_eq!(again, PostureDeclarationStampMigrationReport { stamped: false }, "a second run is a no-op");
}

#[test]
fn a_1_17_stamp_is_refused_and_the_estate_is_unchanged() {
    let storage = in_memory_storage();
    seed_other_row(&storage);
    format_store(&storage).stamp(EstateFormatVersion::V1_17, NOW).unwrap();
    let rows_before = other_rows(&storage);
    let stamp_before = stamp_rows(&storage);
    assert_eq!(
        migrate_posture_declaration_stamp(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW + 60_000),
        Err(PostureDeclarationStampMigrationError::UnsupportedFormat(Some(EstateFormatVersion::V1_17)))
    );
    assert_eq!(format_store(&storage).read_if_present().unwrap(), Some(EstateFormatVersion::V1_17));
    assert_eq!(stamp_rows(&storage), stamp_before, "the stamp row is not rewritten");
    assert_eq!(other_rows(&storage), rows_before);
}

#[test]
fn a_later_stamp_is_refused_and_the_estate_is_unchanged() {
    let later = EstateFormatVersion { major: 1, minor: 20 };
    let storage = in_memory_storage();
    seed_other_row(&storage);
    format_store(&storage).stamp(later, NOW).unwrap();
    let rows_before = other_rows(&storage);
    let stamp_before = stamp_rows(&storage);
    assert_eq!(
        migrate_posture_declaration_stamp(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW + 60_000),
        Err(PostureDeclarationStampMigrationError::UnsupportedFormat(Some(later)))
    );
    assert_eq!(format_store(&storage).read_if_present().unwrap(), Some(later));
    assert_eq!(stamp_rows(&storage), stamp_before, "the stamp row is not rewritten");
    assert_eq!(other_rows(&storage), rows_before);
}

#[test]
fn no_stamp_is_refused_and_no_stamp_is_written() {
    let storage = in_memory_storage();
    seed_other_row(&storage);
    let rows_before = other_rows(&storage);
    assert_eq!(
        migrate_posture_declaration_stamp(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW),
        Err(PostureDeclarationStampMigrationError::UnsupportedFormat(None))
    );
    assert_eq!(format_store(&storage).read_if_present().unwrap(), None);
    assert_eq!(other_rows(&storage), rows_before);
}
