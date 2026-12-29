// codechi:test zit
//! Unit tests: TEXT primary-key row keys.

use super::*;
use crate::{
    BackendConfiguration, Column, ColumnDeclaration, EstateConfiguration, SchemaDeclaration,
    Storage, TableDeclaration, TypedValue,
};
use uuid::Uuid;

fn make_storage() -> crate::test_scratch::Scratched<SqliteStorage> {
    let scratch = crate::test_scratch::ScratchDir::new("text_pk_row_key");
    let path = scratch.path().join("estate.sqlite");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 },
    );
    let storage = SqliteStorage::new(config).expect("open sqlite");
    let schema = SchemaDeclaration::new(
        "text-pk-row-key-test",
        1,
        vec![
            TableDeclaration::new(
                "kg_facts",
                vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("note")],
                vec!["id".to_string()],
            ),
        ],
    );
    storage.open(&schema).expect("open schema");
    crate::test_scratch::Scratched::new(storage, scratch)
}

/// A TEXT-PK row is stored whole (a NUL and its tail included), and the
/// key a later delete announces is the insert's,
/// `deterministic_row_key` of the whole text, for UUID text and every
/// other form (SPEC D-1, LOCUSKIT_SPEC B-7c).
#[test]
fn matching_keys_are_the_insert_keys_and_text_is_stored_whole() {
    let storage = make_storage();
    let rs = Storage::row_store(&*storage);
    for id in [
        "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D",
        "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D\0x",
        "a1b2c3d4e5f64a7b8c9d0e1f2a3b4c5d",
        "{a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d}",
        "fact-not-a-uuid",
    ] {
        let mut values = std::collections::BTreeMap::new();
        values.insert("id".into(), TypedValue::Text(id.into()));
        values.insert("note".into(), TypedValue::Text("gate".into()));
        let handle = rs.insert("kg_facts", values).expect("insert");
        assert_eq!(handle.key, crate::row_key_derivation::deterministic_row_key(id), "{id:?}: insert key");
        let predicate = StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(id.into()));
        let rows = rs.query("kg_facts", Some(&predicate), &[], None, None).expect("query");
        assert_eq!(rows.len(), 1, "{id:?}: found by its whole text");
        assert_eq!(rows[0].get("id"), Some(&TypedValue::Text(id.into())), "{id:?}: stored whole");
        let guard = storage.inner.lock().unwrap();
        let keys = fetch_matching_keys(&guard.conn, guard.schema.as_ref(), "kg_facts", &predicate).expect("fetch keys");
        assert_eq!(keys, vec![handle.key], "{id:?}: the announced key is the insert's");
    }
}

/// A predicate that names a column the table does not have is an error, not
/// an empty key list: an empty list would let the write that follows proceed
/// with no key announced. The read must fail.
#[test]
fn fetch_matching_keys_raises_when_the_predicate_names_a_missing_column() {
    let storage = make_storage();
    let predicate = StoragePredicate::Eq(Column::new("kg_facts", "no_such_column"), TypedValue::Text("x".into()));
    let guard = storage.inner.lock().unwrap();
    let result = fetch_matching_keys(&guard.conn, guard.schema.as_ref(), "kg_facts", &predicate);
    assert!(result.is_err(), "a predicate naming a missing column must raise, not return no keys");
}
