use super::*;
use persistence_kit::error::StorageResult;
use persistence_kit::types::RowHandle;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub(super) struct PagingRows {
    pub(super) inner: Arc<dyn RowStore>,
    pub(super) armed: Arc<AtomicBool>,
    pub(super) reads: Arc<AtomicUsize>,
    pub(super) target: String,
}

impl RowStore for PagingRows {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.inner.insert(table, values)
    }
    fn upsert(&self, table: &str, values: BTreeMap<String, TypedValue>, columns: &[String]) -> StorageResult<RowHandle> {
        self.inner.upsert(table, values, columns)
    }
    fn update(&self, table: &str, values: BTreeMap<String, TypedValue>, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.update(table, values, predicate)
    }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.delete(table, predicate)
    }
    fn query(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        self.inner.query(table, predicate, order, limit, offset)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.inner.count(table, predicate)
    }
    fn query_skip_corrupt(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> {
        if table == T_DRAWERS && self.armed.load(Ordering::SeqCst) && self.reads.fetch_add(1, Ordering::SeqCst) == 1 {
            let id = StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(self.target.clone()));
            assert_eq!(self.inner.update(T_DRAWERS, BTreeMap::from([("subject".into(), TypedValue::Text("paid".into()))]), &id)?, 1);
        }
        self.inner.query_skip_corrupt(table, predicate, order, limit, offset)
    }
}
