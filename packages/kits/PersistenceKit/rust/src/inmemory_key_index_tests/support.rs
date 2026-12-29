//! Shared fixtures of the InMemory key-index tests: table names, operand builders and the keyed stores.

use crate::inmemory::InMemoryStorage;
use crate::predicate::StoragePredicate;
use crate::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use crate::storage::Storage;
use crate::types::{Column, TypedValue};
use std::collections::BTreeMap;
use uuid::Uuid;

pub(super) const KIT: &str = "key-index-test";
pub(super) const KV: &str = "kv";
pub(super) const UKV: &str = "ukv";
pub(super) const IKV: &str = "ikv";
pub(super) const NKV: &str = "nkv";
pub(super) const LOG: &str = "log";
pub(super) const TF: &str = "termfreqs";
pub(super) const PAGES: &str = "pages";
pub(super) const LEDGER: &str = "ledger";

// ─────────────────────────────────────────────────────────────────
// Fixtures
// ─────────────────────────────────────────────────────────────────

pub(super) fn text(value: &str) -> TypedValue {
    TypedValue::Text(value.to_string())
}

pub(super) fn eq(table: &str, column: &str, value: TypedValue) -> StoragePredicate {
    StoragePredicate::Eq(Column::new(table, column), value)
}

pub(super) fn open_with(tables: Vec<TableDeclaration>) -> InMemoryStorage {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    storage
        .open(&SchemaDeclaration::new(KIT, 1, tables))
        .expect("open schema");
    storage
}

/// A table with one key column `key` (the primary key, named `id`) and an int `v`.
pub(super) fn id_v_table(name: &str, key: ColumnDeclaration) -> TableDeclaration {
    TableDeclaration::new(
        name,
        vec![key, ColumnDeclaration::int("v")],
        vec!["id".to_string()],
    )
}

pub(super) fn id_v_row(id: TypedValue, v: i64) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), id),
        ("v".to_string(), TypedValue::Int(v)),
    ])
}

/// A store of one `id_v` table holding one row per key; the row for `keys[i]` has `v == i`.
fn id_v_store(table: TableDeclaration, keys: Vec<TypedValue>) -> InMemoryStorage {
    let name = table.name.clone();
    let storage = open_with(vec![table]);
    let rows = storage.row_store();
    for (v, key) in keys.into_iter().enumerate() {
        rows.insert(&name, id_v_row(key, v as i64))
            .expect("insert id_v row");
    }
    storage
}

/// `kv`: text primary key `id`, and an int `v`.
pub(super) fn kv_store(ids: &[String]) -> InMemoryStorage {
    id_v_store(
        id_v_table(KV, ColumnDeclaration::text("id")),
        ids.iter().map(|id| text(id)).collect(),
    )
}

/// Identifiers `k0` .. `k{count-1}`.
pub(super) fn numbered(count: usize) -> Vec<String> {
    (0..count).map(|i| format!("k{i}")).collect()
}

/// `ukv`: Uuid primary key `id`, and an int `v`.
pub(super) fn ukv_store(ids: &[Uuid]) -> InMemoryStorage {
    id_v_store(
        id_v_table(UKV, ColumnDeclaration::uuid("id")),
        ids.iter().map(|id| TypedValue::Uuid(*id)).collect(),
    )
}

/// `ikv`: Int primary key `id`, holding 0 .. 8.
pub(super) fn ikv_store() -> InMemoryStorage {
    id_v_store(
        id_v_table(IKV, ColumnDeclaration::int("id")),
        (0..8).map(TypedValue::Int).collect(),
    )
}

/// `nkv`: nullable text primary key `id`. Three text keys and one NULL key. Insert
/// does not check NOT NULL, so the NULL key is stored as written.
pub(super) fn nkv_store() -> InMemoryStorage {
    id_v_store(
        id_v_table(NKV, ColumnDeclaration::text("id").nullable()),
        vec![text("k0"), text("k1"), text("k2"), TypedValue::Null],
    )
}

/// `termfreqs`: composite primary key (`term`, `item_id`), the shape of an inverted index.
pub(super) fn termfreqs_store(pairs: &[(&str, &str)]) -> InMemoryStorage {
    let storage = open_with(vec![TableDeclaration::new(
        TF,
        vec![
            ColumnDeclaration::text("term"),
            ColumnDeclaration::text("item_id"),
            ColumnDeclaration::int("freq"),
        ],
        vec!["term".to_string(), "item_id".to_string()],
    )]);
    let rows = storage.row_store();
    for (term, item_id) in pairs {
        rows.insert(
            TF,
            BTreeMap::from([
                ("term".to_string(), text(term)),
                ("item_id".to_string(), text(item_id)),
                ("freq".to_string(), TypedValue::Int(1)),
            ]),
        )
        .expect("insert termfreq row");
    }
    storage
}
