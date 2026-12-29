// codechi:test zit
// primary_key_letter_case_parity_tests.rs
//
// A stored id is the exact text written, in every backend.
// SQLite keeps a TEXT primary key under BINARY collation, so two ids that
// differ only in letter case are two rows; shipped estates hold both spellings
// (Swift writes uppercase UUID text, Rust lowercase). The in-memory backend
// must give the same stored rows for the same writes.

use persistence_kit::{
    inmemory::InMemoryStorage, BackendConfiguration, ColumnDeclaration, EstateConfiguration, SchemaDeclaration,
    SqliteStorage, Storage, StorageError, TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use uuid::Uuid;

use crate::common;

use common::{ScratchDir};

const UPPER: &str = "2A691720-47C1-5315-BB2E-254154ADBE43";

fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new("letter-case-kit", 1, vec![
        TableDeclaration::new(
            "widgets",
            vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("note")],
            vec!["id".to_string()],
        ),
        TableDeclaration::new(
            "gadgets",
            vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("note"), ColumnDeclaration::text("extra").nullable()],
            vec!["id".to_string()],
        ),
    ])
}

/// (backend label, storage) pairs, one per backend.
type NamedStorages = Vec<(&'static str, Box<dyn Storage>)>;

/// Both backends, and the scratch directory the SQLite one lives in (keep it
/// alive while the storages are used; it is removed when it drops).
fn backends() -> (NamedStorages, ScratchDir) {
    let scratch = ScratchDir::new("pk_letter_case");
    let path = scratch.path().join("estate.sqlite");
    let sqlite = SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: path.to_string_lossy().into_owned(),
        busy_timeout_secs: 5.0,
    }))
    .expect("open sqlite storage");
    let memory = InMemoryStorage::with_estate(Uuid::new_v4());
    sqlite.open(&schema()).unwrap();
    memory.open(&schema()).unwrap();
    (vec![("sqlite", Box::new(sqlite)), ("in-memory", Box::new(memory))], scratch)
}

fn row(id: TypedValue, note: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([("id".to_string(), id), ("note".to_string(), TypedValue::Text(note.into()))])
}

fn text(id: &str) -> TypedValue { TypedValue::Text(id.into()) }

/// The stored rows as (id, note), sorted by id bytes.
fn stored(storage: &dyn Storage) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = storage.row_store().query("widgets", None, &[], None, None).unwrap()
        .into_iter()
        .map(|r| match (r.get("id"), r.get("note")) {
            (Some(TypedValue::Text(id)), Some(TypedValue::Text(note))) => (id.clone(), note.clone()),
            other => panic!("unexpected row {other:?}"),
        })
        .collect();
    rows.sort();
    rows
}

#[test]
fn upserts_under_both_spellings_keep_two_rows_in_both_backends() {
    let lower = UPPER.to_lowercase();
    let (storages, _scratch) = backends();
    for (name, storage) in storages {
        let rows = storage.row_store();
        let conflict = ["id".to_string()];
        rows.upsert("widgets", row(text(UPPER), "upper"), &conflict).unwrap();
        rows.upsert("widgets", row(text(&lower), "lower"), &conflict).unwrap();
        // The same spelling again updates its own row only.
        rows.upsert("widgets", row(text(&lower), "lower 2"), &conflict).unwrap();
        assert_eq!(stored(storage.as_ref()), vec![(UPPER.into(), "upper".into()), (lower.clone(), "lower 2".into())],
            "{name}");
    }
}

#[test]
fn insert_under_the_other_spelling_is_a_new_row_and_the_same_spelling_is_a_duplicate() {
    let lower = UPPER.to_lowercase();
    let (storages, _scratch) = backends();
    for (name, storage) in storages {
        let rows = storage.row_store();
        rows.insert("widgets", row(text(UPPER), "upper")).unwrap();
        rows.insert("widgets", row(text(&lower), "lower")).unwrap();
        let again = rows.insert("widgets", row(text(&lower), "again"));
        assert!(matches!(again, Err(StorageError::DuplicateKey { .. })), "{name}: {again:?}");
        assert_eq!(stored(storage.as_ref()), vec![(UPPER.into(), "upper".into()), (lower.clone(), "lower".into())],
            "{name}");
    }
}

/// A `Uuid` id is stored as its uppercase text, so a later `Text` write of
/// that text is the same row, and its lowercase text another row.
#[test]
fn a_uuid_value_is_the_row_of_its_uppercase_text() {
    let lower = UPPER.to_lowercase();
    let id = Uuid::parse_str(UPPER).unwrap();
    let (storages, _scratch) = backends();
    for (name, storage) in storages {
        let rows = storage.row_store();
        let conflict = ["id".to_string()];
        rows.insert("widgets", row(TypedValue::Uuid(id), "uuid")).unwrap();
        rows.upsert("widgets", row(text(UPPER), "text"), &conflict).unwrap();
        rows.upsert("widgets", row(text(&lower), "lower"), &conflict).unwrap();
        assert_eq!(stored(storage.as_ref()), vec![(UPPER.into(), "text".into()), (lower.clone(), "lower".into())],
            "{name}");
    }
}

/// A `Uuid` and its uppercase text are one stored value, as SQLite stores a
/// `Uuid`: an upsert of the `Uuid` over the row keyed by the text merges into
/// it (the column it does not name keeps its value), and a `Uuid` or
/// uppercase-text operand finds the row while the lowercase text does not.
#[test]
fn a_uuid_and_its_text_are_one_stored_value_in_both_backends() {
    let id = Uuid::parse_str(UPPER).unwrap();
    let lower = UPPER.to_lowercase();
    let column = || persistence_kit::Column::new("gadgets", "id");
    let eq = |v: TypedValue| persistence_kit::StoragePredicate::Eq(column(), v);
    let (storages, _scratch) = backends();
    for (name, storage) in storages {
        let rows = storage.row_store();
        let mut first = row(text(UPPER), "text");
        first.insert("extra".into(), TypedValue::Text("kept".into()));
        rows.insert("gadgets", first).unwrap();
        rows.upsert("gadgets", row(TypedValue::Uuid(id), "uuid"), &["id".to_string()]).unwrap();
        let stored = rows.query("gadgets", None, &[], None, None).unwrap();
        assert_eq!(stored.len(), 1, "{name}");
        assert_eq!(stored[0].get("note"), Some(&TypedValue::Text("uuid".into())), "{name}");
        assert_eq!(stored[0].get("extra"), Some(&TypedValue::Text("kept".into())), "{name}");
        let count = |p| rows.query("gadgets", Some(&p), &[], None, None).unwrap().len();
        assert_eq!(count(eq(TypedValue::Uuid(id))), 1, "{name}");
        assert_eq!(count(eq(text(UPPER))), 1, "{name}");
        assert_eq!(count(persistence_kit::StoragePredicate::In(column(), vec![TypedValue::Uuid(id)])), 1, "{name}");
        assert_eq!(count(eq(text(&lower))), 0, "{name}");
        // A row written as the Uuid is found by its uppercase text too.
        let other = Uuid::new_v4();
        rows.insert("gadgets", row(TypedValue::Uuid(other), "other")).unwrap();
        assert_eq!(count(eq(text(&other.to_string().to_uppercase()))), 1, "{name}");
        let updated = rows.update("gadgets", BTreeMap::from([("note".to_string(), TypedValue::Text("updated".into()))]),
            &eq(TypedValue::Uuid(other))).unwrap();
        assert_eq!(updated, 1, "{name}");
    }
}
