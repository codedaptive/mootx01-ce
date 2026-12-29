//! Setup for the unobserved-update tests: a SQLite estate with three `things`
//! rows, the raw connection that plants an undecodable cell, the rename update
//! and the subscription helper.

use crate::common::ScratchDir;
use persistence_kit::{
    BackendConfiguration, Column, ColumnDeclaration, EstateCacheConfig, EstateConfiguration,
    SchemaDeclaration, SqliteStorage, Storage, StorageEvent, StoragePredicate, StorageResult,
    TableChange, TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use uuid::Uuid;

const OWNER: &str = "22222222-2222-4222-8222-222222222222";

pub(super) struct Fixture {
    pub(super) storage: Arc<SqliteStorage>,
    path: String,
    /// The ids of the rows named "a" (the two an update matches), then "b".
    pub(super) ids: [Uuid; 3],
    _dir: ScratchDir,
}

/// Three `things` rows, two named "a"; `cached` installs the cache's
/// all-tables subscription.
pub(super) fn fixture(cached: bool) -> Fixture {
    let dir = ScratchDir::new("pk-unobserved-update");
    let path = dir.file("estate.sqlite");
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 5.0 },
    );
    config.cache_config =
        if cached { EstateCacheConfig::new(true, 10_000_000, 2) } else { EstateCacheConfig::disabled() };
    let storage = Arc::new(SqliteStorage::new(config).expect("open sqlite storage"));
    storage.open(&SchemaDeclaration::new("pk-unobserved-update", 1, vec![
        TableDeclaration::new("things", vec![
            ColumnDeclaration::uuid("id"),
            ColumnDeclaration::uuid("owner_id"),
            ColumnDeclaration::text("name"),
        ], vec!["id".to_owned()]),
        TableDeclaration::new("others", vec![ColumnDeclaration::uuid("id")], vec!["id".to_owned()]),
    ])).expect("open schema");
    let ids = [Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()];
    for (id, name) in ids.iter().zip(["a", "a", "b"]) {
        storage.row_store().insert("things", BTreeMap::from([
            ("id".to_owned(), TypedValue::Uuid(*id)),
            ("owner_id".to_owned(), TypedValue::Uuid(Uuid::parse_str(OWNER).unwrap())),
            ("name".to_owned(), TypedValue::Text(name.to_owned())),
        ])).expect("insert");
    }
    Fixture { storage, path, ids, _dir: dir }
}

impl Fixture {
    fn raw(&self) -> rusqlite::Connection {
        persistence_kit::sqlite_open_v2(&self.path, rusqlite::OpenFlags::default())
            .expect("SQLite initialization must succeed")
            .expect("raw open")
    }

    /// Plant an owner_id the typed reader refuses in the rows named "a".
    pub(super) fn corrupt(&self) {
        self.raw().execute_batch(r#"UPDATE "things" SET "owner_id" = 'not-a-uuid' WHERE "name" = 'a'"#)
            .expect("plant an undecodable cell");
    }

    /// `name` = "z" where `name` = "a".
    pub(super) fn rename(&self) -> StorageResult<usize> {
        self.storage.row_store().update(
            "things",
            BTreeMap::from([("name".to_owned(), TypedValue::Text("z".to_owned()))]),
            &StoragePredicate::Eq(Column::new("things", "name"), TypedValue::Text("a".to_owned())),
        )
    }

    /// The stored names, read raw because a planted cell refuses typed reads.
    pub(super) fn names(&self) -> Vec<String> {
        self.raw().prepare(r#"SELECT "name" FROM "things" ORDER BY "name""#).unwrap()
            .query_map([], |row| row.get(0)).unwrap()
            .collect::<Result<_, _>>().unwrap()
    }

    pub(super) fn observe(&self, table: &str, events: &[StorageEvent]) -> Receiver<TableChange> {
        self.storage.observer().observe(table, events.iter().copied().collect()).unwrap()
    }
}
