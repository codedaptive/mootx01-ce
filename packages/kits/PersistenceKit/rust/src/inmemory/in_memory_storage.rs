//! InMemoryStorage: the in-memory backend's storage type and its constructors.

use super::in_memory_row_store::InMemoryRowStore;
use super::state::State;
use crate::caching_row_store::CachingRowStore;
use crate::observer::{BlobObserverHub, ObserverHub};
use crate::row_store::RowStore;
use crate::storage::{BackendConfiguration, EstateConfiguration};
use crate::tx_coordinator::TxCoordinator;
use std::sync::{Arc, Mutex};
#[cfg(test)]
use std::sync::atomic::AtomicUsize;

mod inmemory_run_admitted_ladder;
#[cfg(test)]
mod inmemory_run_admitted_ladder_tests;
mod storage_impl;
#[cfg(test)]
mod storage_impl_open_existing_tests;
mod storage_introspection_impl;
mod storage_transaction_impl;
pub use inmemory_run_admitted_ladder::inmemory_run_admitted_ladder;

// ----- public storage type -----

pub struct InMemoryStorage {
    configuration: EstateConfiguration,
    state: Arc<Mutex<State>>,
    hub: Arc<ObserverHub>,
    /// Blob observer hub: fans out blob put/delete events to all active
    /// incremental replication sessions. Separate from the row hub because
    /// blob changes do not filter by table name — every subscriber gets every
    /// blob event.
    blob_hub: Arc<BlobObserverHub>,
    /// Single shared dataset store for this storage's lifetime. A per-call
    /// fresh instance would hand each caller an independent empty store —
    /// two `dataset_store()` calls must observe the same tables.
    dataset_store: Arc<crate::dataset_store::InMemoryDatasetStore>,
    /// Monotone counter of transaction rollbacks. Stored separately from
    /// `state` because `state` is snapshot/restored on rollback — putting the
    /// counter there would reset it on every rollback, losing the history.
    rollback_count: Arc<Mutex<i64>>,
    /// Test seam: counts each row a predicate is evaluated on by `query`,
    /// `count`, `update` and `delete`, and each row the upsert conflict check
    /// is evaluated on, summed over every call on this storage. Kept outside
    /// `state` as `rollback_count` is, so a restore on rollback does not reset it.
    #[cfg(test)]
    rows_evaluated: Arc<AtomicUsize>,
    /// Transaction owner and foreign-write gate,
    /// shared with every sub-store this storage hands out. A transaction
    /// mutates the live state and restores a whole-state snapshot on
    /// rollback, so a write from another thread made while it is open would
    /// be erased by that rollback, and two interleaved transactions would
    /// erase each other's writes. The coordinator makes another thread's
    /// transaction and plain writes wait for the open one instead.
    tx_coord: Arc<TxCoordinator>,
    cache: Option<Arc<CachingRowStore>>,
    invalidator: Option<crate::cache_invalidator::CacheInvalidatorRunner>,
}

impl InMemoryStorage {
    #[cfg(test)]
    pub(crate) fn cache_invalidator_probe(&self) -> Option<crate::cache_invalidator::InvalidatorProbe> {
        self.invalidator.as_ref().map(|runner| runner.probe())
    }

    /// Test seam: the number of rows a predicate has been evaluated on by
    /// `query`, `count`, `update` and `delete` (`delete_sync` included), plus
    /// the rows the upsert conflict check has been evaluated on (`upsert_sync`
    /// included), summed over every call on this storage, including writes a
    /// later rollback undid. Each evaluation adds one.
    #[cfg(test)]
    pub(crate) fn rows_evaluated(&self) -> usize {
        self.rows_evaluated.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub(crate) fn base_row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(InMemoryRowStore {
            state: self.state.clone(),
            hub: self.hub.clone(),
            tx_coord: self.tx_coord.clone(),
            #[cfg(test)]
            rows_evaluated: self.rows_evaluated.clone(),
        })
    }

    /// Test seam (`test-support` only outside unit tests): counts the unserved
    /// tickets of the one write queue: writes and transaction openers parked
    /// behind the holder, plus a queued write until its turn ends; a transaction
    /// bracket's owner is not counted.
    #[cfg(any(test, feature = "test-support"))]
    pub fn gate_waiter_count(&self) -> usize {
        self.tx_coord.waiter_count()
    }

    pub fn new(configuration: EstateConfiguration) -> Self {
        assert!(
            matches!(configuration.backend, BackendConfiguration::InMemory),
            "InMemoryStorage requires BackendConfiguration::InMemory"
        );
        let mut storage = InMemoryStorage {
            configuration,
            state: Arc::new(Mutex::new(State::default())),
            hub: Arc::new(ObserverHub::new()),
            blob_hub: Arc::new(BlobObserverHub::new()),
            dataset_store: Arc::new(crate::dataset_store::InMemoryDatasetStore::new()),
            rollback_count: Arc::new(Mutex::new(0)),
            #[cfg(test)]
            rows_evaluated: Arc::new(AtomicUsize::new(0)),
            tx_coord: Arc::new(TxCoordinator::new()),
            cache: None,
            invalidator: None,
        };
        if storage.configuration.cache_config.enabled {
            let cache = Arc::new(CachingRowStore::new(storage.base_row_store(), storage.configuration.cache_config.clone()));
            let hub = storage.hub.clone();
            let (subscription_id, receiver) = hub.subscribe_all();
            storage.invalidator = Some(crate::cache_invalidator::CacheInvalidatorRunner::start(
                &cache, receiver, move || hub.unsubscribe_all(subscription_id),
            ));
            storage.cache = Some(cache);
        }
        storage
    }

    /// Convenience constructor for tests.
    pub fn with_estate(estate_id: uuid::Uuid) -> Self {
        Self::new(EstateConfiguration::new(
            estate_id,
            BackendConfiguration::InMemory,
        ))
    }
}
