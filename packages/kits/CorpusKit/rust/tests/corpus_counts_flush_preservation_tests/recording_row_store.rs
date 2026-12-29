// A row store that logs every table-addressed call before forwarding it.
// Past 150 lines: one test double implementing the RowStore trait; its impls work as one, so they stay in one file.
use super::*;

// ─── Vocabulary observation: recording row store ─────────────────────────────

/// One table-addressed call a row store received, in call order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TableAccess {
    pub(crate) operation: &'static str,
    pub(crate) table: String,
}

/// The log every recording row store in a case appends to.
pub(crate) type AccessLog = Arc<Mutex<Vec<TableAccess>>>;

/// Forwards every call unchanged to the real row store. Each call is logged with
/// the table it names before it is forwarded, so a call the real store rejects
/// is still in the log.
pub(crate) struct RecordingRowStore {
    pub(crate) inner: Arc<dyn RowStore>,
    pub(crate) log: AccessLog,
}

impl RecordingRowStore {
    pub(crate) fn record(&self, operation: &'static str, table: &str) {
        self.log
            .lock()
            .expect("access log lock")
            .push(TableAccess {
                operation,
                table: table.to_string(),
            });
    }
}

/// Wrap `inner` so every call made through the returned row store is logged to `log`.
pub(crate) fn recording(inner: Arc<dyn RowStore>, log: &AccessLog) -> Arc<dyn RowStore> {
    Arc::new(RecordingRowStore {
        inner,
        log: Arc::clone(log),
    })
}

impl RowStore for RecordingRowStore {
    fn insert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
    ) -> StorageResult<RowHandle> {
        self.record("insert", table);
        self.inner.insert(table, values)
    }

    fn insert_sync(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
    ) -> StorageResult<RowHandle> {
        self.record("insert_sync", table);
        self.inner.insert_sync(table, values)
    }

    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        self.record("upsert", table);
        self.inner.upsert(table, values, conflict_columns)
    }

    fn upsert_sync(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        self.record("upsert_sync", table);
        self.inner.upsert_sync(table, values, conflict_columns)
    }

    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        self.record("update", table);
        self.inner.update(table, values, predicate)
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.record("delete", table);
        self.inner.delete(table, predicate)
    }

    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.record("delete_sync", table);
        self.inner.delete_sync(table, predicate)
    }

    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.record("query", table);
        self.inner.query(table, predicate, order_by, limit, offset)
    }

    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.record("query_projected", table);
        self.inner
            .query_projected(table, columns, predicate, order_by, limit, offset)
    }

    fn query_skip_corrupt(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.record("query_skip_corrupt", table);
        self.inner
            .query_skip_corrupt(table, predicate, order_by, limit, offset)
    }

    fn query_projected_skip_corrupt(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.record("query_projected_skip_corrupt", table);
        self.inner
            .query_projected_skip_corrupt(table, columns, predicate, order_by, limit, offset)
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.record("count", table);
        self.inner.count(table, predicate)
    }
}
