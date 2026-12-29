// codechi:test zit
//! Inserts, upserts, updates, deletes and column backfill keep the declared index exact.

use crate::schema_migrations_seam::inmemory_run_admitted_ladder;
use super::scan_helpers::{all_rows, count_counted, hop, query_counted, query_rows, scan};
use super::support::{ITEMS, ab_index, col, eq, item, items_store, source_index, text};
use crate::inmemory::InMemoryStorage;
use crate::predicate::StoragePredicate;
use crate::schema::{ColumnDeclaration, IndexDeclaration, SchemaOperation};
use crate::storage::Storage;
use std::collections::BTreeMap;

// ─────────────────────────────────────────────────────────────────
// Mutation sites keep the index exact
// ─────────────────────────────────────────────────────────────────

/// The source_id `value` is found by the index path (`expected` rows, each
/// evaluated once) and the result equals the scan.
pub(super) fn assert_source_found(storage: &InMemoryStorage, value: &str, expected: usize) {
    let p = eq("source_id", text(value));
    let (rows, evaluated) = query_counted(storage, &p);
    assert_eq!(rows.len(), expected, "rows holding source_id {value}");
    assert_eq!(evaluated, expected, "source_id {value} evaluates only its {expected} candidates");
    assert_eq!(rows, query_rows(storage, ITEMS, &scan(&p)), "source_id {value} equals the scan");
}

#[test]
fn insert_is_findable_by_its_indexed_value() {
    let storage = items_store();
    let mut row = item(0);
    row.insert("id".to_string(), text("i9"));
    row.insert("source_id".to_string(), text("s9"));
    storage.row_store().insert(ITEMS, row).expect("insert");
    assert_source_found(&storage, "s9", 1);
    assert_source_found(&storage, "s0", 2);
}

#[test]
fn upsert_hit_rewriting_the_indexed_column_moves_its_entry() {
    let storage = items_store();
    let mut row = item(0);
    row.insert("source_id".to_string(), text("s7"));
    storage.row_store().upsert(ITEMS, row, &["id".to_string()]).expect("upsert hit");
    assert_source_found(&storage, "s0", 1);
    assert_source_found(&storage, "s7", 1);
}

#[test]
fn upsert_miss_is_findable() {
    let storage = items_store();
    let mut row = item(0);
    row.insert("id".to_string(), text("i8"));
    row.insert("source_id".to_string(), text("s8"));
    storage.row_store().upsert(ITEMS, row, &["id".to_string()]).expect("upsert miss");
    assert_source_found(&storage, "s8", 1);
}

#[test]
fn upsert_miss_displacing_a_row_drops_the_displaced_entries() {
    let storage = items_store();
    // The conflict column matches no row, but the written id holds i0's slot:
    // the insert replaces i0.
    let mut row = item(0);
    row.insert("note".to_string(), text("zz"));
    row.insert("source_id".to_string(), text("s6"));
    storage.row_store().upsert(ITEMS, row, &["note".to_string()]).expect("upsert miss displacing");
    assert_eq!(all_rows(&storage, ITEMS).len(), 8, "the displaced row is replaced");
    assert_source_found(&storage, "s0", 1);
    assert_source_found(&storage, "s6", 1);
}

#[test]
fn update_rewriting_the_indexed_column_moves_its_entry() {
    let storage = items_store();
    let updated = storage
        .row_store()
        .update(ITEMS, BTreeMap::from([("source_id".to_string(), text("s5"))]), &eq("id", text("i2")))
        .expect("update");
    assert_eq!(updated, 1);
    assert_source_found(&storage, "s1", 1);
    assert_source_found(&storage, "s5", 1);
}

#[test]
fn delete_drops_its_entries() {
    let storage = items_store();
    assert_eq!(storage.row_store().delete(ITEMS, &eq("id", text("i2"))).expect("delete"), 1);
    assert_source_found(&storage, "s1", 1);
}

#[test]
fn add_column_backfill_under_a_declared_index_is_findable() {
    let storage = items_store();
    let origin = || ColumnDeclaration::text("origin").with_default(text("o1"));
    let origin_index = IndexDeclaration::new("idx_items_origin", ITEMS, vec!["origin".to_string()]);
    // The index is registered by the hop, before the backfill; the schema's
    // own index list does not name it, so only the backfill's rebuild can
    // make the backfilled values findable.
    inmemory_run_admitted_ladder(&storage, &hop(
            1,
            vec![
                SchemaOperation::AddIndex(origin_index),
                SchemaOperation::AddColumn { table: ITEMS.to_string(), column: origin() },
            ],
            vec![source_index(), ab_index()],
        ))
        .expect("add an indexed column with a default");
    let o1 = StoragePredicate::Eq(col(ITEMS, "origin"), text("o1"));
    let (count, _) = count_counted(&storage, ITEMS, &o1);
    assert_eq!(count, 8, "every backfilled row is found by the index");
    let (count, evaluated) = count_counted(&storage, ITEMS, &StoragePredicate::Eq(col(ITEMS, "origin"), text("o2")));
    assert_eq!((count, evaluated), (0, 0), "a value no row holds evaluates nothing");
}
