//! Commit-notification setup: the backends, the fixture, observe/insert/drain helpers, the SQLite dataset fixture.

use crate::common;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, SchemaDeclaration, SqliteStorage,
    Storage, StorageError, StorageEvent, TableChange, TableDeclaration, TypedValue,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use uuid::Uuid;
use common::ScratchDir;

#[derive(Clone, Copy, Debug)]
pub(super) enum Backend {
    Sqlite,
    InMemory,
}

pub(super) const BACKENDS: [Backend; 2] = [Backend::Sqlite, Backend::InMemory];

pub(super) struct Fixture {
    // Dropped first, so the storage closes before its directory goes.
    pub(super) storage: Arc<dyn Storage>,
    // SQLite only; removed as the fixture drops, pass or fail.
    _dir: Option<ScratchDir>,
}

pub(super) fn fixture(backend: Backend) -> Fixture {
    let (storage, dir): (Arc<dyn Storage>, _) = match backend {
        Backend::Sqlite => {
            let dir = ScratchDir::new("commit-notification");
            let path = dir.file("n.sqlite");
            let storage = SqliteStorage::new(EstateConfiguration::new(
                Uuid::new_v4(),
                BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
            ))
            .expect("open sqlite storage");
            (Arc::new(storage), Some(dir))
        }
        Backend::InMemory => (Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())), None),
    };
    storage
        .open(&SchemaDeclaration::new(
            "commit-notification",
            1,
            vec![TableDeclaration::new(
                "items",
                vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("val")],
                vec!["id".to_string()],
            )],
        ))
        .expect("open schema");
    Fixture { storage, _dir: dir }
}

pub(super) fn observe(storage: &Arc<dyn Storage>) -> Receiver<TableChange> {
    storage.observer().observe("items", BTreeSet::from([StorageEvent::Insert])).unwrap()
}

pub(super) fn insert(storage: &dyn Storage, id: Uuid) -> Result<(), StorageError> {
    storage
        .row_store()
        .insert(
            "items",
            BTreeMap::from([
                ("id".to_string(), TypedValue::Uuid(id)),
                ("val".to_string(), TypedValue::Text("v".into())),
            ]),
        )
        .map(|_| ())
}

/// Every change delivered so far. Delivery is synchronous on both backends
/// (a channel send inside the write or the COMMIT), so nothing is in flight.
pub(super) fn drained(rx: &Receiver<TableChange>) -> Vec<Uuid> {
    rx.try_iter().filter_map(|c| c.row_key).collect()
}

pub(super) fn rolled_back() -> StorageError {
    StorageError::BackendError { underlying: "rolled back on purpose".into() }
}

pub(super) fn sqlite_with_dataset() -> (Fixture, Uuid, Receiver<TableChange>) {
    let fx = fixture(Backend::Sqlite);
    let id = Uuid::new_v4();
    fx.storage
        .dataset_store()
        .unwrap()
        .create_dataset(
            id,
            &persistence_kit::dataset_store::DatasetSchema {
                columns: vec![ColumnDeclaration::text("k"), ColumnDeclaration::text("v")],
                primary_key_column: Some("k".into()),
            },
            &[],
        )
        .unwrap();
    let rx = fx
        .storage
        .observer()
        .observe(&persistence_kit::dataset_store::dataset_table_name(id), BTreeSet::from([StorageEvent::Insert]))
        .unwrap();
    (fx, id, rx)
}

pub(super) fn dataset_rows(keys: &[&str]) -> Vec<BTreeMap<String, TypedValue>> {
    keys.iter()
        .map(|k| {
            BTreeMap::from([
                ("k".to_string(), TypedValue::Text((*k).into())),
                ("v".to_string(), TypedValue::Text("v".into())),
            ])
        })
        .collect()
}
