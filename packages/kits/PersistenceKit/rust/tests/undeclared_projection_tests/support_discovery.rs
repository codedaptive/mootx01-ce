//! A SQLite dataset whose schema discovery fails: its table replaced by a view over a dropped table.

use crate::common;
use common::items_schema::items_schema;
use common::raw_sqlite::raw_sqlite;
use common::{ScratchDir, Scratched};
use persistence_kit::dataset_store::{dataset_table_name, DatasetSchema};
use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, EstateCacheConfig, EstateConfiguration, SqliteStorage,
    Storage,
};
use uuid::Uuid;

/// A SQLite estate holding one dataset whose schema discovery fails.
pub(super) struct BrokenDiscovery {
    /// The store that created the dataset, opened before the swap.
    pub(super) original: Scratched<SqliteStorage>,
    /// The estate file.
    pub(super) path: String,
    /// The estate id, for opening another store on `path`.
    pub(super) estate: Uuid,
    /// The dataset.
    pub(super) id: Uuid,
}

/// A plaintext SQLite store on `path` with `items` declared and the cache off.
pub(super) fn open_sqlite_store(estate: Uuid, path: &str) -> SqliteStorage {
    let mut config = EstateConfiguration::new(
        estate,
        BackendConfiguration::Sqlite { path: path.to_owned(), busy_timeout_secs: 5.0 },
    );
    config.cache_config = EstateCacheConfig::disabled();
    let storage = SqliteStorage::new(config).expect("open sqlite storage");
    storage.open(&items_schema()).expect("open schema");
    storage
}

/// A dataset (`id`, `label`, no rows) whose table a second connection then
/// replaces with a view over a table it drops, so `PRAGMA table_info` on it
/// errors; the premise is proved on a fresh connection before returning.
pub(super) fn dataset_with_broken_discovery() -> BrokenDiscovery {
    let dir = ScratchDir::new("pk_undeclared_discovery");
    let path = dir.file("estate.sqlite");
    let estate = Uuid::new_v4();
    let original = open_sqlite_store(estate, &path);
    let id = Uuid::new_v4();
    let schema = DatasetSchema {
        columns: vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("label")],
        primary_key_column: None,
    };
    original.dataset_store().expect("dataset store").create_dataset(id, &schema, &[]).expect("create_dataset");

    let table = dataset_table_name(id);
    raw_sqlite(&path)
        .execute_batch(&format!(
            r#"CREATE TABLE "gone"("x" TEXT);
               DROP TABLE "{table}";
               CREATE VIEW "{table}" AS SELECT "x" AS "id", "x" AS "label" FROM "gone";
               DROP TABLE "gone";"#
        ))
        .expect("replace the dataset table with a view over a dropped table");
    let discovery = raw_sqlite(&path).prepare(&format!(r#"PRAGMA table_info("{table}")"#)).map(drop);
    assert!(
        matches!(&discovery, Err(e) if e.to_string().contains("no such table: main.gone")),
        "premise: schema discovery on the broken view must fail: {discovery:?}"
    );
    BrokenDiscovery { original: Scratched::new(original, dir), path, estate, id }
}
