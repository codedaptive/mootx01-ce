// codechi:test zit
//! The update carries the row on PostgreSQL.

use persistence_kit::dataset_store::{dataset_table_name, DatasetSchema};
use persistence_kit::{ColumnDeclaration, Storage, TypedValue};
use std::collections::BTreeMap;
use uuid::Uuid;

use super::support::*;
use super::support_tables::*;
use super::support_checks::*;
use super::support_checks_keys::*;
use super::support_checks_generated::*;

// ── PostgreSQL ───────────────────────────────────────────────────────────

#[test]
fn postgres_update_carries_post_update_row_per_row() {
    let Some((_db, storage)) = pg_storage("postgres_update_carries_post_update_row_per_row") else { return };
    check_update_carries_post_update_row_per_row(&storage, Path::Pooled);
}

#[test]
fn postgres_update_matching_no_row_emits_no_change() {
    let Some((_db, storage)) = pg_storage("postgres_update_matching_no_row_emits_no_change") else { return };
    check_update_matching_no_row_emits_no_change(&storage);
}

#[test]
fn postgres_failed_update_emits_no_change() {
    let Some((_db, storage)) = pg_storage("postgres_failed_update_emits_no_change") else { return };
    check_failed_update_emits_no_change(&storage);
}

#[test]
fn postgres_rolled_back_update_emits_no_change() {
    let Some((_db, storage)) = pg_storage("postgres_rolled_back_update_emits_no_change") else { return };
    check_rolled_back_update_emits_no_change(&storage);
}

/// The transaction row store's update carries its rows once the block commits.
#[test]
fn postgres_committed_transaction_update_carries_row() {
    let Some((_db, storage)) = pg_storage("postgres_committed_transaction_update_carries_row") else { return };
    check_update_carries_post_update_row_per_row(&storage, Path::Transaction);
}

#[test]
fn postgres_update_rewriting_primary_key_carries_post_update_row_and_key() {
    let Some((_db, storage)) =
        pg_storage("postgres_update_rewriting_primary_key_carries_post_update_row_and_key")
    else {
        return;
    };
    check_update_rewriting_primary_key(&storage, Path::Pooled);
}

/// Rust-only: the transaction row store is a second implementation here.
#[test]
fn postgres_update_rewriting_primary_key_carries_post_update_row_and_key_in_transaction() {
    let Some((_db, storage)) =
        pg_storage("postgres_update_rewriting_primary_key_carries_post_update_row_and_key_in_transaction")
    else {
        return;
    };
    check_update_rewriting_primary_key(&storage, Path::Transaction);
}

#[test]
fn postgres_text_primary_key_update_carries_row_under_delete_key() {
    let Some((_db, storage)) = pg_storage("postgres_text_primary_key_update_carries_row_under_delete_key") else {
        return;
    };
    check_text_primary_key_update(&storage);
}

/// A STORED generated column over the SET column: each change carries the
/// recomputed value of its row.
#[test]
fn postgres_update_carries_post_update_generated_column() {
    let Some((_db, storage)) = pg_storage("postgres_update_carries_post_update_generated_column") else {
        return;
    };
    check_update_carries_post_update_generated_column(&storage);
}

/// A rewritten TEXT key emits under the deterministic key of the new text, which
/// the later delete announces too.
#[test]
fn postgres_text_primary_key_rewrite_emits_under_delete_key() {
    let Some((_db, storage)) = pg_storage("postgres_text_primary_key_rewrite_emits_under_delete_key") else {
        return;
    };
    check_text_primary_key_rewrite(&storage);
}

/// An undeclared table keyed by a physical `row_id`: its read path decodes no
/// columns, so the change carries the key column alone.
fn check_undeclared_row_id_update(storage: &dyn Storage, path: Path) {
    open_with(storage, vec![]);
    let dataset = Uuid::new_v4();
    let schema = DatasetSchema {
        columns: vec![ColumnDeclaration::uuid("row_id"), ColumnDeclaration::text("name"), ColumnDeclaration::text("v")],
        primary_key_column: None,
    };
    storage
        .dataset_store()
        .expect("dataset store")
        .create_dataset(dataset, &schema, &[])
        .expect("create the undeclared table");
    let table = dataset_table_name(dataset);
    let row_id = Uuid::new_v4();
    storage.row_store().insert(&table, keyless_row(row_id, "a", "x")).expect("seed the row");
    let rx = observe(storage, &table);
    let count = in_path(storage, path, |rows| rows.update(&table, set_v("y"), &eq(&table, "name", text("a"))))
        .expect("update the row");
    assert_eq!(count, 1, "the update matches the one row");

    let changes = changes_after(&rx, 1);
    assert_eq!(changes.len(), 1, "one change, got {changes:?}");
    assert_eq!(changes[0].row_key, Some(row_id), "the change is keyed by row_id");
    assert_eq!(
        changes[0].values,
        Some(BTreeMap::from([("row_id".to_string(), TypedValue::Uuid(row_id))])),
        "an undeclared table's change carries only row_id"
    );
}

#[test]
fn postgres_undeclared_row_id_update_carries_only_row_id() {
    let Some((_db, storage)) = pg_storage("postgres_undeclared_row_id_update_carries_only_row_id") else { return };
    check_undeclared_row_id_update(&storage, Path::Pooled);
}

/// Rust-only: the transaction row store is a second implementation here.
#[test]
fn postgres_undeclared_row_id_update_carries_only_row_id_in_transaction() {
    let Some((_db, storage)) =
        pg_storage("postgres_undeclared_row_id_update_carries_only_row_id_in_transaction")
    else {
        return;
    };
    check_undeclared_row_id_update(&storage, Path::Transaction);
}

/// PostgreSQL leaves changed_columns `None` while values carries the row.
#[test]
fn postgres_update_keeps_changed_columns_nil() {
    let Some((_db, storage)) = pg_storage("postgres_update_keeps_changed_columns_nil") else { return };
    check_update_changed_columns(&storage, None);
}
