// Storage, transaction and row store wrappers that report to the probe.
// Past 150 lines: one test double implementing the Storage, StorageTransaction and RowStore traits; its impls work as one, so they stay in one file.
use super::*;

/// A Storage that forwards to a real one and routes every row store and transaction
/// through the probe. Schema and the rest of the storage surface pass straight through.
pub(crate) struct ProbeStorage {
    pub(crate) inner: Arc<dyn Storage>,
    pub(crate) probe: Arc<Probe>,
}

impl Storage for ProbeStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(ProbeRowStore {
            inner: self.inner.row_store(),
            probe: Arc::clone(&self.probe),
        })
    }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> {
        self.inner.blob_store()
    }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> {
        self.inner.audit_log()
    }
    fn observer(&self) -> Arc<dyn StorageObserver> {
        self.inner.observer()
    }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open(schema)
    }
    fn close(&self) -> StorageResult<()> {
        self.inner.close()
    }
    fn current_schema_version(&self) -> StorageResult<i32> {
        self.inner.current_schema_version()
    }
    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> {
        self.inner.current_schema_version_for(kit_id)
    }
    fn rename_schema_kit(
        &self,
        old_kit_id: &str,
        new_kit_id: &str,
    ) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old_kit_id, new_kit_id)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.migrate(schema)
    }
    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.probe.record("transaction", "", format!("{isolation:?}"));
        let probe = Arc::clone(&self.probe);
        // The inner transaction commits when the closure returns Ok and rolls back when it
        // returns Err. The late body fault returns Err after the owner block returned Ok, so
        // the inner transaction sees a body error and rolls back the real writes the block
        // made; no COMMIT is attempted on this path.
        self.inner
            .transaction(isolation, &mut |txn: &dyn StorageTransaction| {
                let view = ProbeTransaction {
                    rows: Arc::new(ProbeRowStore {
                        inner: txn.row_store(),
                        probe: Arc::clone(&probe),
                    }),
                    blobs: txn.blob_store(),
                    audit: txn.audit_log(),
                };
                let outcome = block(&view);
                if outcome.is_ok() && probe.faults.lock().expect("faults").fail_late_body {
                    return Err(injected("INJECTED_LATE_BODY_FAULT"));
                }
                outcome
            })
    }
}

/// The transactional view the probe hands to a block.
pub(crate) struct ProbeTransaction {
    pub(crate) rows: Arc<dyn RowStore>,
    pub(crate) blobs: Arc<dyn persistence_kit::BlobStore>,
    pub(crate) audit: Arc<dyn persistence_kit::AuditLog>,
}

impl StorageTransaction for ProbeTransaction {
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::clone(&self.rows)
    }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> {
        Arc::clone(&self.blobs)
    }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> {
        Arc::clone(&self.audit)
    }
}

/// A RowStore that logs each call before it forwards, so a call the backend rejects is
/// still in the log. It applies the armed faults and forwards every other call.
pub(crate) struct ProbeRowStore {
    pub(crate) inner: Arc<dyn RowStore>,
    pub(crate) probe: Arc<Probe>,
}

impl RowStore for ProbeRowStore {
    fn insert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
    ) -> StorageResult<RowHandle> {
        self.probe.record("insert", table, String::new());
        self.inner.insert(table, values)
    }

    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        self.probe.record("upsert", table, String::new());
        self.inner.upsert(table, values, conflict_columns)
    }

    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        self.probe.record("update", table, format!("{predicate:?}"));
        self.inner.update(table, values, predicate)
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.probe.record("delete", table, format!("{predicate:?}"));
        let (fail, reports) = {
            let faults = self.probe.faults.lock().expect("faults");
            (
                faults.fail_deletes_on.as_deref() == Some(table),
                if table == COUNTS {
                    faults.counts_delete_reports
                } else {
                    None
                },
            )
        };
        if fail {
            return Err(injected("INJECTED_DELETE_FAULT"));
        }
        if table == COUNTS && self.probe.faults.lock().expect("faults").counts_delete_leaves_row {
            return Ok(1);
        }
        let affected = self.inner.delete(table, predicate)?;
        if table == COUNTS {
            self.probe.counts_deleted.store(true, Ordering::SeqCst);
            if let Some(reported) = reports {
                return Ok(reported);
            }
        }
        Ok(affected)
    }

    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.probe.record("query", table, String::new());
        self.probe.read_fault(table)?;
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
        self.probe.record("query_projected", table, String::new());
        self.probe.read_fault(table)?;
        self.inner
            .query_projected(table, columns, predicate, order_by, limit, offset)
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.probe.record("count", table, String::new());
        self.probe.read_fault(table)?;
        self.inner.count(table, predicate)
    }

    fn query_skip_corrupt(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.probe
            .record("query_skip_corrupt", table, String::new());
        self.probe.read_fault(table)?;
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
        self.probe
            .record("query_projected_skip_corrupt", table, String::new());
        self.probe.read_fault(table)?;
        self.inner
            .query_projected_skip_corrupt(table, columns, predicate, order_by, limit, offset)
    }
}
