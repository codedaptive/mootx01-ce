//! `RacingBacking`, the backing double whose first read races a write for the generation-guard test.

use persistence_kit::caching_row_store::CachingRowStore;
use persistence_kit::{
    OrderClause, RowHandle, RowStore, StorageError, StorageResult, StoragePredicate, StorageRow,
    TypedValue,
};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock, Weak};
use uuid::Uuid;

/// Backing double for the generation-guard test. Its first read snapshots
/// "a". Then a write lands mid-read: the backing changes to "b" and the
/// write's invalidation runs before the read returns. Later reads see "b".
pub(super) struct RacingBacking {
    pub(super) id: Uuid,
    pub(super) value: Mutex<&'static str>,
    pub(super) racing: AtomicBool,
    pub(super) cache: OnceLock<Weak<CachingRowStore>>,
}

impl RacingBacking {
    pub(super) fn new(id: Uuid) -> Self {
        RacingBacking {
            id,
            value: Mutex::new("a"),
            racing: AtomicBool::new(false),
            cache: OnceLock::new(),
        }
    }
}

fn not_used_by_the_test() -> StorageError {
    StorageError::BackendError { underlying: "racing backing: method not used by the test".into() }
}

impl RowStore for RacingBacking {
    fn insert(
        &self,
        _table: &str,
        _values: BTreeMap<String, TypedValue>,
    ) -> StorageResult<RowHandle> {
        Err(not_used_by_the_test())
    }

    fn upsert(
        &self,
        _table: &str,
        _values: BTreeMap<String, TypedValue>,
        _conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        Err(not_used_by_the_test())
    }

    fn update(
        &self,
        _table: &str,
        _values: BTreeMap<String, TypedValue>,
        _predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        Err(not_used_by_the_test())
    }

    fn delete(&self, _table: &str, _predicate: &StoragePredicate) -> StorageResult<usize> {
        Err(not_used_by_the_test())
    }

    fn query(
        &self,
        table: &str,
        _predicate: Option<&StoragePredicate>,
        _order_by: &[OrderClause],
        _limit: Option<usize>,
        _offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        let snapshot = *self.value.lock().unwrap();
        if self.racing.swap(false, Ordering::SeqCst) {
            *self.value.lock().unwrap() = "b";
            if let Some(cache) = self.cache.get().and_then(Weak::upgrade) {
                cache.invalidate(table, Some(self.id));
            }
        }
        Ok(vec![StorageRow::new(BTreeMap::from([
            ("id".to_string(), TypedValue::Uuid(self.id)),
            ("val".to_string(), TypedValue::Text(snapshot.to_string())),
        ]))])
    }

    fn count(&self, _table: &str, _predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        Err(not_used_by_the_test())
    }
}
