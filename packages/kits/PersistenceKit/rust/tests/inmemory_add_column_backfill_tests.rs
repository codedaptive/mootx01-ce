// codechi:test rit
//! K-421: an InMemory `addColumn` backfills existing rows as SQLite does.
//!
//! The rule, identical in both ports:
//! - A column that is not already declared, NOT NULL, with a default that renders
//!   as a literal (Bool, Int, Bitmap, Float, Text, Uuid, Hlc): every existing row
//!   takes the default.
//! - A nullable column touches no row. An old row has no key for it and reads NULL,
//!   never the declared default.
//! - A NOT NULL column with no default, or with a default of another kind (Null,
//!   Timestamp, Blob, Json, Fingerprint, Array): on a populated table the hop fails
//!   with `MigrationFailed` at the hop's `to_version`, the column is not added, and
//!   the version stays at the last committed hop. On an empty table the hop succeeds.
//! - A column the table already declares is skipped, and its rows are not touched.
//!
//! Each test opens version 1, inserts rows, and migrates to version 2 through the
//! public `migrate`, the path the server runs. The rows are read back through the
//! public row store. No sleeps.

use persistence_kit::schema_migrations_seam::inmemory_run_admitted_ladder;
use persistence_kit::error::{StorageError, StorageResult};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::schema::{
    ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration,
};
use persistence_kit::storage::Storage;
use persistence_kit::types::{StorageRow, TypedValue};
use std::collections::BTreeMap;
use substrate_types::hlc::HLC;
use uuid::Uuid;

const KIT: &str = "K421BackfillKit";
const ITEMS: &str = "items";

fn fresh_storage() -> InMemoryStorage {
    InMemoryStorage::with_estate(Uuid::new_v4())
}

/// `items` declares `id` (primary key) and `name`, then `extra`.
fn items_table(extra: Vec<ColumnDeclaration>) -> TableDeclaration {
    let mut columns = vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("name")];
    columns.extend(extra);
    TableDeclaration::new(ITEMS, columns, vec!["id".to_string()])
}

/// Version 1 of the kit: `items` with `extra` on top of `id` and `name`.
fn schema_v1(extra: Vec<ColumnDeclaration>) -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, 1, vec![items_table(extra)])
}

/// Version 2: one hop (1 -> 2) that runs an `AddColumn` for each column in `hop`.
/// The version 2 declaration carries those columns.
fn schema_v2(hop: Vec<ColumnDeclaration>) -> SchemaDeclaration {
    let operations = hop
        .iter()
        .cloned()
        .map(|column| SchemaOperation::AddColumn { table: ITEMS.to_string(), column })
        .collect();
    SchemaDeclaration::new(KIT, 2, vec![items_table(hop)]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations,
    }])
}

/// Inserts one `items` row with `fields` on top of `id` and `name`. Insert applies
/// no defaults, so a column left out of `fields` has no key in the row.
fn insert_item(storage: &InMemoryStorage, fields: Vec<(&str, TypedValue)>) -> Uuid {
    let id = Uuid::new_v4();
    let mut row: BTreeMap<String, TypedValue> = BTreeMap::new();
    row.insert("id".to_string(), TypedValue::Uuid(id));
    row.insert("name".to_string(), TypedValue::Text("old".to_string()));
    for (column, value) in fields {
        row.insert(column.to_string(), value);
    }
    storage.row_store().insert(ITEMS, row).expect("insert items row");
    id
}

/// Reads back the `items` row whose `id` is `id`.
fn read_item(storage: &InMemoryStorage, id: Uuid) -> StorageRow {
    storage
        .row_store()
        .query(ITEMS, None, &[], None, None)
        .expect("query items")
        .into_iter()
        .find(|row| row.get("id") == Some(&TypedValue::Uuid(id)))
        .unwrap_or_else(|| panic!("items row {id} is missing"))
}

/// Opens version 1 with `extra` declared and inserts two rows with no extra values.
fn open_with_two_rows(extra: Vec<ColumnDeclaration>) -> (InMemoryStorage, Uuid, Uuid) {
    let storage = fresh_storage();
    storage.open(&schema_v1(extra)).expect("open schema at version 1");
    let first = insert_item(&storage, vec![]);
    let second = insert_item(&storage, vec![]);
    (storage, first, second)
}

/// Asserts that `outcome` is `MigrationFailed` at version 2, and that its reason
/// names the table, the column, "NOT NULL" and "no default".
fn assert_not_null_without_default_failure(outcome: StorageResult<()>, column: &str) {
    match outcome {
        Err(StorageError::MigrationFailed { version, reason }) => {
            assert_eq!(version, 2, "MigrationFailed carries the failing hop's to_version");
            assert!(reason.contains(ITEMS), "reason names the table: {reason}");
            assert!(reason.contains(column), "reason names the column {column}: {reason}");
            assert!(reason.contains("NOT NULL"), "reason says NOT NULL: {reason}");
            assert!(reason.contains("no default"), "reason says no default: {reason}");
        }
        other => panic!("expected MigrationFailed for a populated table, got {other:?}"),
    }
}

#[test]
fn add_column_not_null_int_default_backfills_old_rows() {
    let (storage, first, second) = open_with_two_rows(vec![]);

    inmemory_run_admitted_ladder(&storage, &schema_v2(vec![ColumnDeclaration::int("score").with_default(TypedValue::Int(7))]))
        .expect("migrate version 1 to version 2");

    assert_eq!(
        read_item(&storage, first).get("score"),
        Some(&TypedValue::Int(7)),
        "the first old row reads the declared default"
    );
    assert_eq!(
        read_item(&storage, second).get("score"),
        Some(&TypedValue::Int(7)),
        "the second old row reads the declared default"
    );
    assert_eq!(storage.current_schema_version_for(KIT).expect("kit version"), 2);
    assert_eq!(storage.current_schema_version().expect("global version"), 2);
}

#[test]
fn add_column_not_null_defaults_backfill_each_kind() {
    let (storage, first, second) = open_with_two_rows(vec![]);
    let uuid_default = Uuid::from_u128(0x0000_0421_0000_4000_8000_0000_0000_0421);
    let hlc_default = HLC { physical_time: 1_700_000_000_000, logical_count: 3, node_id: 7 };
    let expected = vec![
        ("label", TypedValue::Text("x".to_string())),
        ("flag", TypedValue::Bool(true)),
        ("weight", TypedValue::Float(0.5)),
        ("mask", TypedValue::Bitmap(5)),
        ("ref", TypedValue::Uuid(uuid_default)),
        ("stamp", TypedValue::Hlc(hlc_default)),
    ];

    inmemory_run_admitted_ladder(&storage, &schema_v2(vec![
            ColumnDeclaration::text("label").with_default(TypedValue::Text("x".to_string())),
            ColumnDeclaration::bool_col("flag").with_default(TypedValue::Bool(true)),
            ColumnDeclaration::float("weight").with_default(TypedValue::Float(0.5)),
            ColumnDeclaration::bitmap("mask").with_default(TypedValue::Bitmap(5)),
            ColumnDeclaration::uuid("ref").with_default(TypedValue::Uuid(uuid_default)),
            ColumnDeclaration::hlc("stamp").with_default(TypedValue::Hlc(hlc_default)),
        ]))
        .expect("one hop adds six NOT NULL columns with literal defaults");

    for id in [first, second] {
        let row = read_item(&storage, id);
        let mut mismatches = Vec::new();
        for (column, value) in &expected {
            let read = row.get(column);
            if read != Some(value) {
                mismatches.push(format!("{column}: expected {value:?}, read {read:?}"));
            }
        }
        assert!(
            mismatches.is_empty(),
            "old row {id} must read every declared default: {mismatches:?}"
        );
    }
    assert_eq!(storage.current_schema_version_for(KIT).expect("kit version"), 2);
    assert_eq!(storage.current_schema_version().expect("global version"), 2);
}

#[test]
fn add_column_not_null_without_default_fails_on_populated_table() {
    let (storage, first, second) = open_with_two_rows(vec![]);
    let schema = schema_v2(vec![ColumnDeclaration::int("req")]);

    // Refusing the retry proves the column was not declared by the first attempt.
    for attempt in 1..=2 {
        assert_not_null_without_default_failure(inmemory_run_admitted_ladder(&storage, &schema), "req");
        assert_eq!(
            storage.current_schema_version_for(KIT).expect("kit version"),
            1,
            "attempt {attempt}: the kit version stays at the last committed hop"
        );
        assert_eq!(storage.current_schema_version().expect("global version"), 1);
        assert!(read_item(&storage, first).get("req").is_none(), "req is not written into the first old row");
        assert!(read_item(&storage, second).get("req").is_none(), "req is not written into the second old row");
    }
}

#[test]
fn add_column_not_null_timestamp_default_fails_on_populated_table() {
    let (storage, first, second) = open_with_two_rows(vec![]);
    let schema = schema_v2(vec![
        ColumnDeclaration::timestamp("at").with_default(TypedValue::Timestamp(1_700_000_000)),
    ]);

    // Refusing the retry proves the column was not declared by the first attempt.
    for attempt in 1..=2 {
        assert_not_null_without_default_failure(inmemory_run_admitted_ladder(&storage, &schema), "at");
        assert_eq!(
            storage.current_schema_version_for(KIT).expect("kit version"),
            1,
            "attempt {attempt}: the kit version stays at the last committed hop"
        );
        assert_eq!(storage.current_schema_version().expect("global version"), 1);
        assert!(read_item(&storage, first).get("at").is_none(), "at is not written into the first old row");
        assert!(read_item(&storage, second).get("at").is_none(), "at is not written into the second old row");
    }
}

#[test]
fn add_column_nullable_with_default_leaves_old_rows_null() {
    let (storage, first, second) = open_with_two_rows(vec![]);

    inmemory_run_admitted_ladder(&storage, &schema_v2(vec![
            ColumnDeclaration::int("opt").nullable().with_default(TypedValue::Int(9)),
            ColumnDeclaration::bitmap("bits").nullable(),
        ]))
        .expect("migrate version 1 to version 2");

    for id in [first, second] {
        let row = read_item(&storage, id);
        assert!(
            row.get("opt").is_none(),
            "old row {id} has no key for the nullable opt (NULL), not 9; read {:?}",
            row.get("opt")
        );
        assert!(
            row.get("bits").is_none(),
            "old row {id} has no key for the nullable bits (NULL), not 0; read {:?}",
            row.get("bits")
        );
    }
    assert_eq!(storage.current_schema_version_for(KIT).expect("kit version"), 2);
    assert_eq!(storage.current_schema_version().expect("global version"), 2);
}

#[test]
fn add_column_nullable_without_default_leaves_old_rows_null() {
    let (storage, first, second) = open_with_two_rows(vec![]);

    inmemory_run_admitted_ladder(&storage, &schema_v2(vec![ColumnDeclaration::text("note").nullable()]))
        .expect("migrate version 1 to version 2");

    for id in [first, second] {
        let row = read_item(&storage, id);
        assert!(
            row.get("note").is_none(),
            "old row {id} has no key for the nullable note (NULL); read {:?}",
            row.get("note")
        );
    }
    assert_eq!(storage.current_schema_version_for(KIT).expect("kit version"), 2);
    assert_eq!(storage.current_schema_version().expect("global version"), 2);
}

#[test]
fn add_column_not_null_without_default_succeeds_on_empty_table() {
    let storage = fresh_storage();
    storage.open(&schema_v1(vec![])).expect("open schema at version 1");

    inmemory_run_admitted_ladder(&storage, &schema_v2(vec![ColumnDeclaration::int("req")]))
        .expect("an empty table takes a NOT NULL column with no default");

    assert_eq!(storage.current_schema_version_for(KIT).expect("kit version"), 2);
    assert_eq!(storage.current_schema_version().expect("global version"), 2);
}

#[test]
fn add_column_present_column_leaves_rows_untouched() {
    let storage = fresh_storage();
    storage
        .open(&schema_v1(vec![ColumnDeclaration::int("score")]))
        .expect("open schema at version 1");
    let id = insert_item(&storage, vec![("score", TypedValue::Int(3))]);

    inmemory_run_admitted_ladder(&storage, &schema_v2(vec![ColumnDeclaration::int("score").with_default(TypedValue::Int(7))]))
        .expect("migrate version 1 to version 2");

    assert_eq!(
        read_item(&storage, id).get("score"),
        Some(&TypedValue::Int(3)),
        "the column is already declared, so the row keeps its own value"
    );
    assert_eq!(storage.current_schema_version_for(KIT).expect("kit version"), 2);
    assert_eq!(storage.current_schema_version().expect("global version"), 2);
}
