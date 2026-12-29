// codechi:test zit
//! Key deletes after schema operations, and the unchanged delete errors.

use crate::schema_migrations_seam::inmemory_run_admitted_ladder;
use super::scan_comparison::delete_counted;
use super::support::{KIT, KV, LEDGER, eq, kv_store, numbered, text};
use super::table_fixtures::ledger_store;
use crate::error::StorageError;
use crate::schema::{ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration};
use crate::storage::Storage;
use crate::types::TypedValue;

// ─────────────────────────────────────────────────────────────────
// Schema operations
// ─────────────────────────────────────────────────────────────────

#[test]
fn t5_key_delete_after_dropping_the_key_column_matches_nothing() {
    let storage = kv_store(&numbered(8));
    let after_drop = SchemaDeclaration::new(
        KIT,
        2,
        vec![TableDeclaration::new(
            KV,
            vec![ColumnDeclaration::int("v")],
            Vec::new(),
        )],
    )
    .with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::DropColumn {
            table: KV.to_string(),
            column_name: "id".to_string(),
        }],
    }]);
    inmemory_run_admitted_ladder(&storage, &after_drop)
        .expect("drop the key column");

    let removed = storage
        .row_store()
        .delete(KV, &eq(KV, "id", text("k3")))
        .expect("delete");
    assert_eq!(removed, 0, "no row holds an id once the column is dropped");
    assert_eq!(
        storage.row_store().count(KV, None).expect("count"),
        8,
        "the delete removes no row"
    );
}

#[test]
fn t5_added_non_key_column_leaves_key_delete_exact() {
    let storage = kv_store(&numbered(8));
    let bump = || ColumnDeclaration::int("bump").with_default(TypedValue::Int(0));
    let after_add = SchemaDeclaration::new(
        KIT,
        2,
        vec![TableDeclaration::new(
            KV,
            vec![
                ColumnDeclaration::text("id"),
                ColumnDeclaration::int("v"),
                bump(),
            ],
            vec!["id".to_string()],
        )],
    )
    .with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::AddColumn {
            table: KV.to_string(),
            column: bump(),
        }],
    }]);
    inmemory_run_admitted_ladder(&storage, &after_add)
        .expect("add a NOT NULL column with a default");

    let (removed, evaluated) = delete_counted(&storage, KV, &eq(KV, "id", text("k3")));
    assert_eq!(removed, 1, "the key delete still finds its row");
    assert_eq!(
        evaluated, 1,
        "and it evaluates its one candidate, not all 8 rows"
    );
}

// ─────────────────────────────────────────────────────────────────
// Errors, unchanged
// ─────────────────────────────────────────────────────────────────

#[test]
fn delete_on_missing_table_is_invalid_query() {
    let storage = kv_store(&numbered(2));
    let err = storage
        .row_store()
        .delete("no_such_table", &eq("no_such_table", "id", text("k0")))
        .expect_err("a missing table is an error");
    assert!(
        matches!(err, StorageError::InvalidQuery { .. }),
        "got {err:?}"
    );
}

#[test]
fn delete_on_append_only_table_is_append_only_violation() {
    let storage = ledger_store();
    let err = storage
        .row_store()
        .delete(LEDGER, &eq(LEDGER, "id", text("e1")))
        .expect_err("an append-only table refuses delete");
    match err {
        StorageError::AppendOnlyViolation { table } => assert_eq!(table, LEDGER),
        other => panic!("expected AppendOnlyViolation, got {other:?}"),
    }
    assert_eq!(
        storage.row_store().count(LEDGER, None).expect("count"),
        1,
        "the refused delete removes nothing"
    );
}
