// codechi:test zit

use crate::common::TestDatabase;
use persistence_kit::error::StorageError;
use persistence_kit::schema::{Migration, SchemaDeclaration, SchemaOperation};
use persistence_kit::Storage;
use super::support::*;
use super::support_assertions::*;


#[test]
fn pg_table_exists_is_true_for_a_declared_present_table() {
    let Some(db) = TestDatabase::from_env("pg_table_exists_present") else { return };
    let storage = storage_at(&db);
    assert_declared_table_is_present(&storage);
}

#[test]
fn pg_table_exists_is_false_for_an_absent_name() {
    let Some(db) = TestDatabase::from_env("pg_table_exists_absent") else { return };
    let storage = storage_at(&db);
    assert_absent_name_is_absent(&storage);
}

#[test]
fn pg_table_exists_is_case_sensitive() {
    let Some(db) = TestDatabase::from_env("pg_table_exists_case") else { return };
    let storage = storage_at(&db);
    storage.open(&schema(1, vec![table("t")])).expect("kit declares t");
    assert_eq!(storage.table_exists("t"), Ok(true), "control: the lowercase name is present");
    assert_eq!(storage.table_exists("T"), Ok(false), "PostgreSQL quotes the name, so T is not t");
}

#[test]
fn pg_table_exists_refuses_an_invalid_identifier() {
    let Some(db) = TestDatabase::from_env("pg_table_exists_invalid") else { return };
    let storage = storage_at(&db);
    storage.open(&schema(1, vec![table("t")])).expect("kit declares t");
    assert_invalid_identifiers_are_refused(&storage);
}

#[test]
fn pg_table_exists_refuses_the_reserved_prefix_case_sensitively() {
    let Some(db) = TestDatabase::from_env("pg_table_exists_reserved") else { return };
    let storage = storage_at(&db);
    storage.open(&schema(1, vec![table("t")])).expect("kit declares t");
    assert_eq!(storage.table_exists("_storagekit_meta"), Err(reserved("_storagekit_meta")));
    assert_eq!(
        storage.table_exists("_STORAGEKIT_meta"),
        Ok(false),
        "the reserved check is exact on PostgreSQL, so this name is only looked up"
    );
}

#[test]
fn pg_table_exists_returns_backend_unavailable_after_close() {
    let Some(db) = TestDatabase::from_env("pg_table_exists_closed") else { return };
    let storage = storage_at(&db);
    storage.open(&schema(1, vec![table("t")])).expect("kit declares t");
    storage.close().expect("close");
    let closed = storage.table_exists("t");
    assert!(
        matches!(closed, Err(StorageError::BackendUnavailable { .. })),
        "a closed pool must not answer false: {closed:?}"
    );
}
