//! The `records` base under OWNER_KIT: its declarations, seed row, pinned hop, and the absence checks.

use persistence_kit::{
    ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, Storage, TableDeclaration,
    TypedValue,
};
use std::collections::BTreeMap;
use uuid::Uuid;

/// The kit id the S-88, S-89 and K-631 vectors open under. It is the Swift
/// `MigrateFailureDeclarations` kit id, so the Rust and Swift test names pair
/// under R-260.
pub(super) const OWNER_KIT: &str = "MigrateOwner";

/// The base layout the S-88, S-89 and K-631 vectors start from: `records(id uuid
/// pk, name text)` at version 1, with one empty 0 -> 1 hop. The caller seeds one
/// row with `seed_one_record`.
pub(super) fn records_v1() -> SchemaDeclaration {
    SchemaDeclaration::new(
        OWNER_KIT,
        1,
        vec![TableDeclaration::new(
            "records",
            vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("name")],
            vec!["id".to_string()],
        )],
    )
    .with_migrations(vec![Migration { from_version: 0, to_version: 1, operations: vec![] }])
}

/// Insert the one `records` row every K-631 and S-89 vector starts from. The row
/// gives the first hop's `score` step something to backfill, so a backfill that
/// was not undone is visible in the stored row.
pub(super) fn seed_one_record(storage: &dyn Storage) {
    storage
        .row_store()
        .insert(
            "records",
            BTreeMap::from([
                ("id".to_string(), TypedValue::Uuid(Uuid::new_v4())),
                ("name".to_string(), TypedValue::Text("seed".to_string())),
            ]),
        )
        .expect("seed one records row");
}

/// The pinned K-631 operations for the 1 -> 2 hop, in order. `score` is `Int NOT
/// NULL DEFAULT 0`, so InMemory and PostgreSQL backfill the populated row with 0.
/// `ref_id` is `UUID NOT NULL` with no default, and that step fails: InMemory and
/// PostgreSQL refuse it on a table that holds rows, and SQLite refuses it whether
/// or not the table holds rows. Every backend reports `MigrationFailed` at
/// version 2.
fn pinned_hop_1_to_2() -> Migration {
    Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![
            SchemaOperation::AddColumn {
                table: "records".to_string(),
                column: ColumnDeclaration::int("score").with_default(TypedValue::Int(0)),
            },
            SchemaOperation::AddColumn {
                table: "records".to_string(),
                column: ColumnDeclaration::uuid("ref_id"),
            },
        ],
    }
}

/// The version 2 target of the pinned first hop. `extra_tables` are declared
/// alongside `records` with their final layouts.
pub(super) fn pinned_records_v2(extra_tables: Vec<TableDeclaration>) -> SchemaDeclaration {
    let mut tables = vec![TableDeclaration::new(
        "records",
        vec![
            ColumnDeclaration::uuid("id"),
            ColumnDeclaration::text("name"),
            ColumnDeclaration::int("score").with_default(TypedValue::Int(0)),
            ColumnDeclaration::uuid("ref_id"),
        ],
        vec!["id".to_string()],
    )];
    tables.extend(extra_tables);
    SchemaDeclaration::new(OWNER_KIT, 2, tables).with_migrations(vec![
        Migration { from_version: 0, to_version: 1, operations: vec![] },
        pinned_hop_1_to_2(),
    ])
}

/// `table` is not physically present: a read of it fails. SQLite and PostgreSQL
/// select `*` for a table nothing declares, so a table that exists reads whether
/// or not it is registered, and this check does not depend on the registry.
pub(super) fn assert_table_absent(storage: &dyn Storage, table: &str) {
    assert!(
        storage.row_store().query(table, None, &[], None, None).is_err(),
        "{table} must not exist after a refused or failed migrate"
    );
}

/// Every stored `records` row lacks each of `keys`, and there are `expected_rows`
/// rows. InMemory keeps the values a row was written with and SQLite selects the
/// physical columns, so a key on a row is the trace a failed hop leaves behind.
/// PostgreSQL selects the registered columns, so there the check is that the
/// registry does not name the keys.
pub(super) fn assert_records_lack(storage: &dyn Storage, keys: &[&str], expected_rows: usize) {
    let rows = storage
        .row_store()
        .query("records", None, &[], None, None)
        .expect("query records");
    assert_eq!(rows.len(), expected_rows, "records: the row count is unchanged");
    for row in &rows {
        for key in keys {
            assert!(
                !row.values.contains_key(*key),
                "a stored records row must not carry {key}: {:?}",
                row.values.get(*key)
            );
        }
    }
}
