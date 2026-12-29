//! Shared fixtures of the InMemory key-index tests: the keyless, page and ledger stores and uuid spellings.

use super::support::{LEDGER, LOG, PAGES, id_v_row, id_v_table, open_with, text};
use crate::inmemory::InMemoryStorage;
use crate::schema::{ColumnDeclaration, TableDeclaration};
use crate::storage::Storage;
use crate::types::TypedValue;
use std::collections::BTreeMap;
use uuid::Uuid;

/// Eight rows: four terms, each with item ids `i0` and `i1`.
pub(super) const GRID: [(&str, &str); 8] = [
    ("t0", "i0"),
    ("t0", "i1"),
    ("t1", "i0"),
    ("t1", "i1"),
    ("t2", "i0"),
    ("t2", "i1"),
    ("t3", "i0"),
    ("t3", "i1"),
];

/// `log`: no primary key. The `row_id` column is what the change stream announces.
pub(super) fn log_store() -> InMemoryStorage {
    let storage = open_with(vec![TableDeclaration::new(
        LOG,
        vec![
            ColumnDeclaration::uuid("row_id"),
            ColumnDeclaration::text("tag"),
            ColumnDeclaration::int("n"),
        ],
        Vec::new(),
    )]);
    let rows = storage.row_store();
    for (n, tag) in ["a", "b", "a", "c", "a", "b"].into_iter().enumerate() {
        rows.insert(
            LOG,
            BTreeMap::from([
                (
                    "row_id".to_string(),
                    TypedValue::Uuid(Uuid::from_u128(0x3000 + n as u128)),
                ),
                ("tag".to_string(), text(tag)),
                ("n".to_string(), TypedValue::Int(n as i64)),
            ]),
        )
        .expect("insert log row");
    }
    storage
}

/// `pages`: text primary key `id`, and a text `slug`.
pub(super) fn pages_store() -> InMemoryStorage {
    open_with(vec![TableDeclaration::new(
        PAGES,
        vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("slug")],
        vec!["id".to_string()],
    )])
}

pub(super) fn page_row(id: &str, slug: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), text(id)),
        ("slug".to_string(), text(slug)),
    ])
}

/// `ledger`: an append-only table holding one row `e1`.
pub(super) fn ledger_store() -> InMemoryStorage {
    let storage = open_with(vec![
        id_v_table(LEDGER, ColumnDeclaration::text("id")).append_only(),
    ]);
    storage
        .row_store()
        .insert(LEDGER, id_v_row(text("e1"), 1))
        .expect("insert ledger row");
    storage
}

/// Uuids whose hex digits include letters (`a`..`f`), so the lowercase and uppercase
/// spellings differ. A digits-only uuid spells the same in both cases and would not
/// tell the two apart.
pub(super) fn uuids(count: u128) -> Vec<Uuid> {
    (0..count).map(|i| Uuid::from_u128(0xA000 + i)).collect()
}

/// The uppercase hyphenated text a Uuid is stored as in the SQLite backend.
pub(super) fn upper(id: Uuid) -> String {
    id.to_string().to_uppercase()
}
