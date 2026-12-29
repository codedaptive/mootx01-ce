//! Cache-wiring setup: the backends, the caching fixture, row and predicate builders, and readers.

use crate::common;
use common::ScratchDir;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    BackendConfiguration, Column, ColumnDeclaration, EstateCacheConfig, EstateConfiguration,
    RowStore, SchemaDeclaration, SqliteStorage, Storage, StorageError, StoragePredicate, StorageRow,
    TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone, Copy, Debug)]
pub(super) enum Backend {
    Sqlite,
    InMemory,
}

pub(super) struct Fixture {
    // Dropped first, so the storage closes before its directory goes.
    pub(super) storage: Arc<dyn Storage>,
    // SQLite only; removed as the fixture drops, pass or fail.
    _dir: Option<ScratchDir>,
}

fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "cache-invalidator-public",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("val")],
            vec!["id".to_string()],
        )],
    )
}

/// Caching enabled with a generous ceiling and sensitivity 2 (non-Secret).
pub(super) fn cache_on() -> EstateCacheConfig {
    EstateCacheConfig::new(true, 10_000_000, 2)
}

pub(super) fn fixture(backend: Backend) -> Fixture {
    let (storage, dir): (Arc<dyn Storage>, Option<ScratchDir>) = match backend {
        Backend::Sqlite => {
            let dir = ScratchDir::new("cache-inv-public");
            let path = dir.file("estate.sqlite");
            let mut config = EstateConfiguration::new(
                Uuid::new_v4(),
                BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
            );
            config.cache_config = cache_on();
            (Arc::new(SqliteStorage::new(config).expect("open sqlite storage")), Some(dir))
        }
        Backend::InMemory => {
            let mut config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
            config.cache_config = cache_on();
            (Arc::new(InMemoryStorage::new(config)), None)
        }
    };
    storage.open(&schema()).expect("open schema");
    Fixture { storage, _dir: dir }
}

pub(super) fn row(id: Uuid, val: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(id)),
        ("val".to_string(), TypedValue::Text(val.into())),
    ])
}

pub(super) fn id_predicate(id: Uuid) -> StoragePredicate {
    StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(id))
}

pub(super) fn text_of(found: &[StorageRow]) -> Option<String> {
    match found.first().and_then(|r| r.get("val")) {
        Some(TypedValue::Text(s)) => Some(s.clone()),
        _ => None,
    }
}

/// Reads the `val` of row `id` through `rows`; `None` when the row is absent.
pub(super) fn val(rows: &dyn RowStore, id: Uuid) -> Option<String> {
    let found = rows
        .query("items", Some(&id_predicate(id)), &[], None, None)
        .expect("query by id");
    text_of(&found)
}

pub(super) fn rolled_back() -> StorageError {
    StorageError::BackendError { underlying: "rolled back on purpose".into() }
}
