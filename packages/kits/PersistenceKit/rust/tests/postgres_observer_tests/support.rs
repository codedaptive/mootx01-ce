//! Shared setup for the observer suite: the schema, the open, rows, predicates and receivers.

use crate::common::TestDatabase;
use persistence_kit::dataset_store::DatasetSchema;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::types::{Column, TypedValue};
use persistence_kit::{
    BackendConfiguration, BlobChange, EstateCacheConfig, EstateConfiguration, PostgresStorage, Storage, StorageError,
    StorageEvent, StoragePredicate, TableChange,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;
use uuid::Uuid;

pub(super) const KIT_ID: &str = "observer-pg-parity";

/// Upper bound on any wait for a change that must arrive.
pub(super) const RECV_TIMEOUT: Duration = Duration::from_secs(10);

fn items_schema() -> SchemaDeclaration {
    let table = TableDeclaration::new(
        "items",
        vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("val")],
        vec!["id".to_string()],
    );
    SchemaDeclaration::new(KIT_ID, 1, vec![table])
}

pub(super) fn pg_config(url: &str, cache: EstateCacheConfig) -> EstateConfiguration {
    let backend = BackendConfiguration::Postgresql {
        connection_string: url.to_string(),
        pool_size: 2,
        connection_timeout_secs: 5.0,
        idle_timeout_secs: 30.0,
    };
    let mut config = EstateConfiguration::new(Uuid::new_v4(), backend);
    config.cache_config = cache;
    config
}

/// A storage on `db` with the `items` table open. Each test has its own database,
/// so each test has its own estate.
pub(super) fn open_storage(db: &TestDatabase, cache: EstateCacheConfig) -> PostgresStorage {
    let storage =
        PostgresStorage::new(pg_config(db.url(), cache)).expect("construct PostgreSQL storage");
    storage.open(&items_schema()).expect("open the items schema");
    storage
}

pub(super) fn items_row(id: Uuid, val: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(id)),
        ("val".to_string(), TypedValue::Text(val.to_string())),
    ])
}

pub(super) fn set_val(val: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([("val".to_string(), TypedValue::Text(val.to_string()))])
}

pub(super) fn id_eq(id: Uuid) -> StoragePredicate {
    StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(id))
}

pub(super) fn val_eq(val: &str) -> StoragePredicate {
    StoragePredicate::Eq(Column::new("items", "val"), TypedValue::Text(val.to_string()))
}

pub(super) fn items_events() -> BTreeSet<StorageEvent> {
    BTreeSet::from([StorageEvent::Insert, StorageEvent::Update, StorageEvent::Delete])
}

/// The next row change on `rx`, or a panic when none arrives within RECV_TIMEOUT.
pub(super) fn next_change(rx: &Receiver<TableChange>) -> TableChange {
    rx.recv_timeout(RECV_TIMEOUT)
        .unwrap_or_else(|e| panic!("expected a change within {RECV_TIMEOUT:?}: {e:?}"))
}

/// The next blob change on `rx`, or a panic when none arrives within RECV_TIMEOUT.
pub(super) fn next_blob(rx: &Receiver<BlobChange>) -> BlobChange {
    rx.recv_timeout(RECV_TIMEOUT)
        .unwrap_or_else(|e| panic!("expected a blob change within {RECV_TIMEOUT:?}: {e:?}"))
}

/// Panics if a row change is pending. Call only after the write under test has returned.
pub(super) fn assert_no_change(rx: &Receiver<TableChange>) {
    match rx.try_recv() {
        Err(TryRecvError::Empty) => {}
        other => panic!("expected no further row change, got {other:?}"),
    }
}

/// Panics if a blob change is pending. Call only after the write under test has returned.
pub(super) fn assert_no_blob(rx: &Receiver<BlobChange>) {
    match rx.try_recv() {
        Err(TryRecvError::Empty) => {}
        other => panic!("expected no further blob change, got {other:?}"),
    }
}

pub(super) fn forced_rollback() -> StorageError {
    StorageError::BackendError {
        underlying: "forced rollback".to_string(),
    }
}

pub(super) fn dataset_schema(primary_key: Option<&str>) -> DatasetSchema {
    DatasetSchema {
        columns: vec![ColumnDeclaration::uuid("row_id"), ColumnDeclaration::text("val")],
        primary_key_column: primary_key.map(str::to_string),
    }
}

pub(super) fn dataset_row(row_id: Uuid, val: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("row_id".to_string(), TypedValue::Uuid(row_id)),
        ("val".to_string(), TypedValue::Text(val.to_string())),
    ])
}
