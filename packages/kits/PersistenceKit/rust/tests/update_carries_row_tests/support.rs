//! Shared fixtures for the update-carries-row tests: write paths, the change stream, reads, the PostgreSQL storage.

use crate::common::{self, TestDatabase};
use persistence_kit::{
    BackendConfiguration, Column, EstateCacheConfig, EstateConfiguration, IsolationLevel,
    PostgresStorage, RowStore, Storage, StorageError, StorageEvent, StoragePredicate, StorageResult,
    StorageTransaction, TableChange, TypedValue,
};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::Receiver;
use std::time::Duration;
use uuid::Uuid;

pub(super) const KIT: &str = "UpdateCarriesRowKit";

/// The longest wait for one change that must arrive. A write that has returned has
/// already emitted its changes, so this bound only runs out when a change is missing.
const CHANGE_WAIT: Duration = Duration::from_secs(10);

pub(super) type Row = BTreeMap<String, TypedValue>;

// ── Write paths and the change stream ────────────────────────────────────

/// Whether a write goes through the pooled row store, or through the row store of a
/// transaction that commits that one write.
#[derive(Clone, Copy)]
pub(super) enum Path {
    Pooled,
    Transaction,
}

/// Runs `op` on the row store of `path`. A transaction commits before it returns.
pub(super) fn in_path<T>(
    storage: &dyn Storage,
    path: Path,
    op: impl Fn(&dyn RowStore) -> StorageResult<T>,
) -> StorageResult<T> {
    match path {
        Path::Pooled => op(&*storage.row_store()),
        Path::Transaction => {
            let out: RefCell<Option<T>> = RefCell::new(None);
            storage.transaction(
                IsolationLevel::ReadCommitted,
                &mut |tx: &dyn StorageTransaction| -> StorageResult<()> {
                    *out.borrow_mut() = Some(op(&*tx.row_store())?);
                    Ok(())
                },
            )?;
            Ok(out.into_inner().expect("the transaction block ran"))
        }
    }
}

pub(super) fn observe(storage: &dyn Storage, table: &str) -> Receiver<TableChange> {
    storage
        .observer()
        .observe(
            table,
            BTreeSet::from([StorageEvent::Insert, StorageEvent::Update, StorageEvent::Delete]),
        )
        .expect("observe the table")
}

/// The changes `rx` delivers after the writes under test returned. Waits up to
/// CHANGE_WAIT for each of the `expected` changes, then takes whatever else is
/// already pending, so a missing or an extra change shows in the length.
pub(super) fn changes_after(rx: &Receiver<TableChange>, expected: usize) -> Vec<TableChange> {
    let mut seen = Vec::new();
    while seen.len() < expected {
        match rx.recv_timeout(CHANGE_WAIT) {
            Ok(change) => seen.push(change),
            Err(_) => break,
        }
    }
    seen.extend(rx.try_iter());
    seen
}

/// Every row of `table`, as the backend's own read returns it.
pub(super) fn read_all(storage: &dyn Storage, table: &str) -> Vec<Row> {
    storage
        .row_store()
        .query(table, None, &[], None, None)
        .expect("read the table back")
        .into_iter()
        .map(|row| row.values)
        .collect()
}

/// The one row of `table` matching `predicate`, as the backend's own read returns it.
pub(super) fn read_one(storage: &dyn Storage, table: &str, predicate: &StoragePredicate) -> Row {
    let mut rows = storage
        .row_store()
        .query(table, Some(predicate), &[], None, None)
        .expect("read the row back");
    assert_eq!(rows.len(), 1, "exactly one row matches the read-back predicate");
    rows.remove(0).values
}

pub(super) fn text(value: &str) -> TypedValue {
    TypedValue::Text(value.to_string())
}

pub(super) fn eq(table: &str, column: &str, value: TypedValue) -> StoragePredicate {
    StoragePredicate::Eq(Column::new(table, column), value)
}

pub(super) fn forced_rollback() -> StorageError {
    StorageError::BackendError { underlying: "forced rollback".to_string() }
}

/// A storage on its own database with the read cache off, or `None` on a skip.
pub(super) fn pg_storage(test: &str) -> Option<(TestDatabase, PostgresStorage)> {
    let base = common::pg_base_url(test)?;
    let db = TestDatabase::create(&base);
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: db.url().to_string(),
            pool_size: 2,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    );
    config.cache_config = EstateCacheConfig::disabled();
    let storage = PostgresStorage::new(config).expect("construct PostgreSQL storage");
    Some((db, storage))
}
