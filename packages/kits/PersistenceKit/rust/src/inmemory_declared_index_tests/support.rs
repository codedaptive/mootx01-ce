//! Shared fixtures of the InMemory declared-index tests: table names, the items table and its stores.

use crate::inmemory::InMemoryStorage;
use crate::predicate::StoragePredicate;
use crate::schema::{ColumnDeclaration, IndexDeclaration, SchemaDeclaration, TableDeclaration};
use crate::storage::Storage;
use crate::types::{Column, TypedValue};
use std::collections::BTreeMap;
use uuid::Uuid;

pub(super) const KIT: &str = "declared-index-test";
pub(super) const ITEMS: &str = "items";
pub(super) const EVENTS: &str = "events";
pub(super) const CORPUS: &str = "corpus_metadata";
pub(super) const SOURCE_IDX: &str = "idx_items_source";
const AB_IDX: &str = "idx_items_ab";

pub(super) type Row = BTreeMap<String, TypedValue>;

// ─────────────────────────────────────────────────────────────────
// Fixtures
// ─────────────────────────────────────────────────────────────────

pub(super) fn text(value: &str) -> TypedValue {
    TypedValue::Text(value.to_string())
}

pub(super) fn col(table: &str, column: &str) -> Column {
    Column::new(table, column)
}

pub(super) fn eq(column: &str, value: TypedValue) -> StoragePredicate {
    StoragePredicate::Eq(col(ITEMS, column), value)
}

pub(super) fn items_table() -> TableDeclaration {
    TableDeclaration::new(
        ITEMS,
        vec![
            ColumnDeclaration::text("id"),
            ColumnDeclaration::text("source_id"),
            ColumnDeclaration::text("a"),
            ColumnDeclaration::text("b"),
            ColumnDeclaration::text("note"),
            ColumnDeclaration::int("n"),
        ],
        vec!["id".to_string()],
    )
}

pub(super) fn source_index() -> IndexDeclaration {
    IndexDeclaration::new(SOURCE_IDX, ITEMS, vec!["source_id".to_string()])
}

pub(super) fn ab_index() -> IndexDeclaration {
    IndexDeclaration::new(AB_IDX, ITEMS, vec!["a".to_string(), "b".to_string()])
}

pub(super) fn note_index() -> IndexDeclaration {
    IndexDeclaration::new("idx_items_note", ITEMS, vec!["note".to_string()])
}

/// Row `i`: id `i{i}`, source_id `s{i/2}`, a `a{i%2}`, b `b{i%4}`, note `n{i%2}`, n `i`.
pub(super) fn item(i: usize) -> Row {
    BTreeMap::from([
        ("id".to_string(), text(&format!("i{i}"))),
        ("source_id".to_string(), text(&format!("s{}", i / 2))),
        ("a".to_string(), text(&format!("a{}", i % 2))),
        ("b".to_string(), text(&format!("b{}", i % 4))),
        ("note".to_string(), text(&format!("n{}", i % 2))),
        ("n".to_string(), TypedValue::Int(i as i64)),
    ])
}

pub(super) fn schema_v1(table: TableDeclaration, indices: Vec<IndexDeclaration>) -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, 1, vec![table]).with_indices(indices)
}

/// `items` opened with `indices`, holding rows 0..8.
pub(super) fn items_store_with(table: TableDeclaration, indices: Vec<IndexDeclaration>) -> InMemoryStorage {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    storage.open(&schema_v1(table, indices)).expect("open items");
    let rows = storage.row_store();
    for i in 0..8 {
        rows.insert(ITEMS, item(i)).expect("insert item");
    }
    storage
}

/// `items` with the source_id index and the composite (a, b) index.
pub(super) fn items_store() -> InMemoryStorage {
    items_store_with(items_table(), vec![source_index(), ab_index()])
}
