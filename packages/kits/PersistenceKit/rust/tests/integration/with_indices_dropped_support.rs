//! Setup shared by the `with_indices_dropped_{refusals,registration,failures,nesting,unwind}_tests` modules: a scratch SQLite
//! estate declaring three indexes on `items` (`idx_a`, `idx_b`, and the UNIQUE
//! `idx_u`), raw connections that read `sqlite_master` beside the storage, and the
//! texts the ended-transaction tests expect.
use crate::common::{ScratchDir, Scratched};
use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, IndexDeclaration, Migration,
    SchemaDeclaration, SchemaOperation, SqliteStorage, Storage, StorageError, TableDeclaration,
};
#[cfg(feature = "test-support")]
use persistence_kit::TypedValue;
use rusqlite::{Connection, OpenFlags, OptionalExtension};
#[cfg(feature = "test-support")]
use std::collections::BTreeMap;
use uuid::Uuid;

pub(crate) const A: &str = "idx_a";
pub(crate) const B: &str = "idx_b";
pub(crate) const U: &str = "idx_u";

pub(crate) fn scratch_path() -> Scratched<String> {
    let dir = ScratchDir::new("pk-indices-dropped");
    Scratched::new(dir.file("estate.sqlite"), dir)
}

pub(crate) fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "indices_dropped",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("a"),
                 ColumnDeclaration::text("b"), ColumnDeclaration::text("u")],
            vec!["id".into()],
        )],
    ).with_indices(vec![
        IndexDeclaration::new(A, "items", vec!["a".into()]),
        IndexDeclaration::new(B, "items", vec!["b".into()]),
        IndexDeclaration::new(U, "items", vec!["u".into()]).unique(),
    ])
}

pub(crate) fn config(path: &str) -> EstateConfiguration {
    EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: path.into(), busy_timeout_secs: 5.0,
    })
}

pub(crate) fn open_storage(path: &str) -> SqliteStorage {
    let storage = SqliteStorage::new(config(path)).expect("construct storage");
    storage.open(&schema()).expect("open schema");
    storage
}

pub(crate) fn raw(path: &str, flags: OpenFlags) -> Connection {
    persistence_kit::sqlite_open_v2(path, flags)
        .expect("initialize SQLite").expect("open SQLite connection")
}

pub(crate) fn index_sql(path: &str, name: &str) -> Option<String> {
    raw(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .query_row("SELECT sql FROM sqlite_master WHERE type = 'index' AND name = ?1", [name], |r| r.get(0))
        .optional().expect("read sqlite_master")
}

pub(crate) fn body_error() -> StorageError {
    StorageError::InvalidQuery { detail: "body failure".into() }
}

/// The base schema at `version`, declaring `idx_a` on `indexed_column` (or no
/// index); version 2 carries the 1 -> 2 migration that adds `idx_a` on `a`.
pub(crate) fn migration_schema(version: i32, indexed_column: Option<&str>) -> SchemaDeclaration {
    let mut declaration = schema();
    declaration.version = version;
    declaration.indices = indexed_column.map(|column| vec![
        IndexDeclaration::new(A, "items", vec![column.into()]),
    ]).unwrap_or_default();
    if version == 2 {
        declaration.migrations = vec![Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![SchemaOperation::AddIndex(
                IndexDeclaration::new(A, "items", vec!["a".into()]),
            )],
        }];
    }
    declaration
}

#[cfg(feature = "test-support")]
pub(crate) fn one_row() -> BTreeMap<String, TypedValue> {
    BTreeMap::from([("id".into(), TypedValue::Text("one".into()))])
}

#[cfg(feature = "test-support")]
pub(crate) const WRITE_REFUSED: &str = "write refused: the transaction ended underneath its block after a failed statement";
#[cfg(feature = "test-support")]
pub(crate) const COMMIT_REFUSED: &str = "COMMIT refused: the transaction ended underneath its block after a failed statement";

/// After a window step whose own statement ended the transaction, a fresh
/// window on the name drops it and recreates it: the name's count is back at 0.
#[cfg(feature = "test-support")]
pub(crate) fn assert_a_fresh_window_drops_and_recreates(storage: &SqliteStorage, path: &str) {
    assert!(index_sql(path, A).is_some());
    storage.with_indices_dropped(&[A], &mut || {
        assert!(index_sql(path, A).is_none(), "a fresh window must drop the index");
        Ok(())
    }).expect("fresh window");
    assert_eq!(index_sql(path, A).as_deref(), Some("CREATE INDEX \"idx_a\" ON \"items\" (\"a\")"));
}
