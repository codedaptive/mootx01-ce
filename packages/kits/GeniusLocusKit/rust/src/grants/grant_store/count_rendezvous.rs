// count_rendezvous.rs — test fixtures for the revoke race: the rendezvous and
// the row store whose `grants` counts wait at it.

use std::collections::BTreeMap;
use std::sync::Arc;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::TypedValue;

/// Holds every caller of `arrive` until `parties` have arrived, or five
/// seconds pass, then releases them all.
pub(super) struct CountRendezvous {
    pub(super) parties: usize,
    pub(super) state: std::sync::Mutex<usize>,
    pub(super) cv: std::sync::Condvar,
}

impl CountRendezvous {
    fn arrive(&self) {
        let mut arrived = self.state.lock().expect("rendezvous lock");
        *arrived += 1;
        if *arrived >= self.parties {
            self.cv.notify_all();
            return;
        }
        let _ = self
            .cv
            .wait_timeout_while(arrived, std::time::Duration::from_secs(5), |n| *n < self.parties)
            .expect("rendezvous wait");
    }
}

/// A row store whose `grants` counts read and then wait at the
/// rendezvous before they return; every other call forwards at once.
pub(super) struct RendezvousCountRowStore {
    pub(super) inner: Arc<dyn persistence_kit::row_store::RowStore>,
    pub(super) rendezvous: Arc<CountRendezvous>,
}

impl persistence_kit::row_store::RowStore for RendezvousCountRowStore {
    fn insert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
    ) -> persistence_kit::error::StorageResult<persistence_kit::types::RowHandle> {
        self.inner.insert(table, values)
    }
    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> persistence_kit::error::StorageResult<persistence_kit::types::RowHandle> {
        self.inner.upsert(table, values, conflict_columns)
    }
    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> persistence_kit::error::StorageResult<usize> {
        self.inner.update(table, values, predicate)
    }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> persistence_kit::error::StorageResult<usize> {
        self.inner.delete(table, predicate)
    }
    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[persistence_kit::predicate::OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> persistence_kit::error::StorageResult<Vec<persistence_kit::types::StorageRow>> {
        self.inner.query(table, predicate, order_by, limit, offset)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> persistence_kit::error::StorageResult<usize> {
        // Read first, then wait: both callers hold their count before
        // either can go on to write.
        let n = self.inner.count(table, predicate)?;
        if table == "grants" {
            self.rendezvous.arrive();
        }
        Ok(n)
    }
}
