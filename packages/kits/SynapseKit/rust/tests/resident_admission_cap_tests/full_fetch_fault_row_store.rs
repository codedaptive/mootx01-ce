//! `FetchFault` and `FullFetchFaultRowStore`: a row store that faults one full fetch
//! of `vectors`.

use super::*;

/// What the faulted full fetch does.
#[derive(Clone, Copy)]
pub(super) enum FetchFault {
    Failing,
    Empty,
}

/// A `RowStore` that faults one full fetch of the `vectors` table.
///
/// The float-index build reads `vectors` three ways: a count, a one-row sample
/// (`limit: Some(1)`), then the full fetch (`limit: None`). Arming the fault
/// lets the count and sample succeed, so the build reserves its charge, and
/// makes the next unlimited `vectors` query fail or return no rows. The fault
/// fires once; later queries forward unchanged.
pub(super) struct FullFetchFaultRowStore {
    pub(super) inner: Arc<dyn RowStore>,
    /// The armed fault, cleared when it fires.
    pub(super) armed: Mutex<Option<FetchFault>>,
}

impl RowStore for FullFetchFaultRowStore {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.inner.insert(table, values)
    }

    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        self.inner.upsert(table, values, conflict_columns)
    }

    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        self.inner.update(table, values, predicate)
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.delete(table, predicate)
    }

    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        if table == "vectors" && limit.is_none() {
            if let Some(fault) = self.armed.lock().unwrap().take() {
                return match fault {
                    FetchFault::Failing => Err(StorageError::BackendError {
                        underlying: "fault injection: full float fetch".to_string(),
                    }),
                    FetchFault::Empty => Ok(Vec::new()),
                };
            }
        }
        self.inner.query(table, predicate, order_by, limit, offset)
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.inner.count(table, predicate)
    }
}
