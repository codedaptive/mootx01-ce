//! The test tables: keyed `notes`, text-keyed `slugs`, and the keyless row-id table.

use persistence_kit::{ColumnDeclaration, SchemaDeclaration, Storage, TableDeclaration, TypedValue};
use std::collections::BTreeMap;
use uuid::Uuid;

use super::support::*;

// ── The keyed table `notes` ──────────────────────────────────────────────

pub(super) const NOTES: &str = "notes";

/// `notes`: a UUID key `id`, a group `grp`, and per-row columns `tag`, `body`, `n`.
pub(super) fn notes_table() -> TableDeclaration {
    TableDeclaration::new(
        NOTES,
        vec![
            ColumnDeclaration::uuid("id"),
            ColumnDeclaration::text("grp"),
            ColumnDeclaration::text("tag"),
            ColumnDeclaration::text("body"),
            ColumnDeclaration::int("n"),
        ],
        vec!["id".to_string()],
    )
}

pub(super) fn open_with(storage: &dyn Storage, tables: Vec<TableDeclaration>) {
    storage.open(&SchemaDeclaration::new(KIT, 1, tables)).expect("open the schema");
}

pub(super) fn note(id: Uuid, grp: &str, tag: &str, body: &str, n: i64) -> Row {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(id)),
        ("grp".to_string(), text(grp)),
        ("tag".to_string(), text(tag)),
        ("body".to_string(), text(body)),
        ("n".to_string(), TypedValue::Int(n)),
    ])
}

pub(super) fn set_body(body: TypedValue) -> Row {
    BTreeMap::from([("body".to_string(), body)])
}

/// Opens `notes` and seeds three rows in group "g", whose unwritten columns differ
/// per row, and one row in group "other" that no update in the tests matches.
pub(super) fn seed_notes(storage: &dyn Storage) -> Vec<Uuid> {
    open_with(storage, vec![notes_table()]);
    let ids = vec![Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()];
    for (i, (id, tag)) in ids.iter().zip(["a", "b", "c"]).enumerate() {
        storage
            .row_store()
            .insert(NOTES, note(*id, "g", tag, "old", i as i64 + 1))
            .expect("seed a row");
    }
    storage
        .row_store()
        .insert(NOTES, note(Uuid::new_v4(), "other", "z", "old", 9))
        .expect("seed the unmatched row");
    ids
}

pub(super) fn read_notes_by_id(storage: &dyn Storage) -> BTreeMap<Uuid, Row> {
    read_all(storage, NOTES)
        .into_iter()
        .map(|row| match row.get("id") {
            Some(TypedValue::Uuid(id)) => (*id, row),
            other => panic!("notes.id reads back as a Uuid, got {other:?}"),
        })
        .collect()
}

pub(super) const SLUGS: &str = "slugs";

/// `slugs`: a single-column TEXT primary key `slug`, and `body`.
pub(super) fn slugs_table() -> TableDeclaration {
    TableDeclaration::new(
        SLUGS,
        vec![ColumnDeclaration::text("slug"), ColumnDeclaration::text("body")],
        vec!["slug".to_string()],
    )
}

pub(super) fn slug_row(slug: &str, body: &str) -> Row {
    BTreeMap::from([("slug".to_string(), text(slug)), ("body".to_string(), text(body))])
}

pub(super) const KEYLESS: &str = "keyless_row_id";

/// A declared table with no primary key, keyed by its `row_id` column.
pub(super) fn keyless_table() -> TableDeclaration {
    TableDeclaration::new(
        KEYLESS,
        vec![ColumnDeclaration::uuid("row_id"), ColumnDeclaration::text("name"), ColumnDeclaration::text("v")],
        vec![],
    )
}

pub(super) fn keyless_row(row_id: Uuid, name: &str, v: &str) -> Row {
    BTreeMap::from([
        ("row_id".to_string(), TypedValue::Uuid(row_id)),
        ("name".to_string(), text(name)),
        ("v".to_string(), text(v)),
    ])
}

pub(super) fn set_v(v: &str) -> Row {
    BTreeMap::from([("v".to_string(), text(v))])
}
