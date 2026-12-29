//! The one-unreadable-row backing store and the enabled cache config the lenient-scan tests share.

use crate::cache_config::EstateCacheConfig;
use crate::error::{StorageError, StorageResult};
use crate::predicate::{OrderClause, StoragePredicate};
use crate::row_store::RowStore;
use crate::types::{RowHandle, StorageRow, TypedValue};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use uuid::Uuid;


/// A backing store whose strict read raises on one unreadable row and whose
/// lenient scan returns the readable row and counts the other, as the SQLite
/// and PostgreSQL row stores do.
pub(super) struct OneUnreadableRowStore {
    readable: StorageRow,
    pub(super) strict_reads: AtomicUsize,
}

impl OneUnreadableRowStore {
    pub(super) fn new(id: Uuid) -> Self {
        let mut values = BTreeMap::new();
        values.insert("id".to_string(), TypedValue::Uuid(id));
        OneUnreadableRowStore { readable: StorageRow::new(values), strict_reads: AtomicUsize::new(0) }
    }
}

impl RowStore for OneUnreadableRowStore {
    fn insert(&self, table: &str, _: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        Ok(RowHandle::new(table, Uuid::new_v4()))
    }
    fn upsert(&self, table: &str, _: BTreeMap<String, TypedValue>, _: &[String]) -> StorageResult<RowHandle> {
        Ok(RowHandle::new(table, Uuid::new_v4()))
    }
    fn update(&self, _: &str, _: BTreeMap<String, TypedValue>, _: &StoragePredicate) -> StorageResult<usize> {
        Ok(0)
    }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> {
        Ok(0)
    }
    fn query(
        &self,
        table: &str,
        _: Option<&StoragePredicate>,
        _: &[OrderClause],
        _: Option<usize>,
        _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.strict_reads.fetch_add(1, Ordering::SeqCst);
        Err(StorageError::CorruptStoredValue {
            table: table.to_string(),
            column: "at".to_string(),
            stored_text: "unreadable".to_string(),
        })
    }
    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> {
        Ok(2)
    }
    fn query_skip_corrupt(
        &self,
        _: &str,
        _: Option<&StoragePredicate>,
        _: &[OrderClause],
        _: Option<usize>,
        _: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        Ok((vec![self.readable.clone()], 1))
    }
    fn query_projected_skip_corrupt(
        &self,
        _: &str,
        _: &[&str],
        _: Option<&StoragePredicate>,
        _: &[OrderClause],
        _: Option<usize>,
        _: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        Ok((vec![self.readable.clone()], 1))
    }
}

pub(super) fn enabled_cache() -> EstateCacheConfig {
    EstateCacheConfig::new(true, 1 << 20, 0)
}

pub(super) fn assert_one_readable_one_skipped(result: (Vec<StorageRow>, usize), id: Uuid, label: &str) {
    let (rows, skipped) = result;
    assert_eq!(rows.len(), 1, "{label}: the readable row comes back");
    assert_eq!(rows[0].get("id"), Some(&TypedValue::Uuid(id)), "{label}");
    assert_eq!(skipped, 1, "{label}: the unreadable row is counted");
}
