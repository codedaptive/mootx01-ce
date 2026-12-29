// codechi:test zit

use crate::common;
use common::ScratchDir;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage};
use uuid::Uuid;

#[test]
fn migrate_preserves_primary_schema_timestamp_columns() {
    use persistence_kit::{
        ColumnDeclaration, SchemaDeclaration, Storage as _, TableDeclaration, TypedValue,
    };
    use std::collections::BTreeMap;

    // Open a fresh SQLite file.
    let scratch = ScratchDir::new("pk_schema_merge");
    let path = scratch.path().join("estate.sqlite");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = SqliteStorage::new(config).expect("open sqlite storage");

    // Primary schema: a table with a timestamp column (`filed_at`).
    // This represents the LocusKit drawer schema opened at estate provision.
    let primary_schema = SchemaDeclaration::new(
        "LocusKit",
        1,
        vec![TableDeclaration::new(
            "drawers",
            vec![
                ColumnDeclaration::uuid("row_id"),
                ColumnDeclaration::timestamp("filed_at"),
                ColumnDeclaration::text("content"),
            ],
            vec!["row_id".to_string()],
        )],
    );
    storage.open(&primary_schema).expect("open primary schema");

    // Insert a row with a Timestamp value so we can read it back.
    let now_secs: i64 = 1_700_000_000;
    let mut row: BTreeMap<String, TypedValue> = BTreeMap::new();
    row.insert("row_id".into(), TypedValue::Uuid(Uuid::new_v4()));
    row.insert("filed_at".into(), TypedValue::Timestamp(now_secs));
    row.insert("content".into(), TypedValue::Text("hello".into()));
    let _handle = storage.row_store().insert("drawers", row).expect("insert drawer row");

    // Secondary schema: a different table (the matrix snapshot table) with no
    // timestamp columns. This simulates the GeniusLocusKitMatrix `migrate` call
    // that must not erase the drawer type hints.
    let secondary_schema = SchemaDeclaration::new(
        "GeniusLocusKitMatrix",
        1,
        vec![TableDeclaration::new(
            "matrix_snapshot",
            vec![
                ColumnDeclaration::text("estate_id"),
                ColumnDeclaration::int("schema_version"),
                ColumnDeclaration::blob("snapshot"),
            ],
            vec!["estate_id".to_string()],
        )],
    );
    storage.migrate(&secondary_schema).expect("migrate secondary schema");

    // After migration: the drawer row must still decode `filed_at` as Timestamp.
    // The drawer's type hints must survive: a schema holding only the matrix table
    // would make `table_column_type("drawers", "filed_at")` return None, and the value
    // would decode as TypedValue::Text (the raw SQLite ISO8601 string).
    let rows = storage
        .row_store()
        .query("drawers", None, &[], Some(10), None)
        .expect("query after migrate");
    assert_eq!(rows.len(), 1, "expected one drawer row after migrate");
    let filed_at = rows[0].values.get("filed_at").expect("filed_at must be present");
    assert!(
        matches!(filed_at, TypedValue::Timestamp(_)),
        "filed_at must decode as Timestamp after migrate, got {:?}",
        filed_at
    );
    // Sanity-check the round-trip value.
    if let TypedValue::Timestamp(ts) = filed_at {
        assert_eq!(*ts, now_secs, "Timestamp round-trip must be exact");
    }
}
