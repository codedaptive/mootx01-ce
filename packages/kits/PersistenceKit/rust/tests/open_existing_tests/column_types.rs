// codechi:test zit
//! open_existing accepts every column type that open created, on SQLite and PostgreSQL.

use crate::common::sqlite_at::sqlite_at;
use crate::common::{ScratchDir, TestDatabase};
use persistence_kit::Storage;
use super::support::*;
use super::support_assertions::*;

/// A second SQLite storage accepts every type the first storage's DDL emitted.
#[test]
fn sqlite_open_existing_accepts_every_column_type_created_by_open() {
    let dir = ScratchDir::new("oex_sqlite_all_types");
    let path = dir.file("estate.sqlite");
    let schema = every_column_type_schema();
    sqlite_at(&path).open(&schema).expect("create every column type");
    assert_eq!(sqlite_at(&path).open_existing(&schema), Ok(()));
}

/// PostgreSQL catalog type spellings must accept every type emitted by `open`.
#[test]
fn pg_open_existing_accepts_every_column_type_created_by_open() {
    let Some(db) = TestDatabase::from_env("pg_open_existing_all_types") else { return };
    let schema = every_column_type_schema();
    storage_at(&db).open(&schema).expect("create every column type on PostgreSQL");
    assert_eq!(storage_at(&db).open_existing(&schema), Ok(()));
}
