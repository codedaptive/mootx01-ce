//! `SqliteStorage`'s probes and test seams.

use super::*;

impl SqliteStorage {
    #[cfg(feature = "test-support")]
    pub fn registered_schema_for_test(&self) -> (Option<SchemaDeclaration>, BTreeMap<String, String>) {
        let inner = self.inner.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        (inner.schema.clone(), inner.table_kit_ids.clone())
    }

    #[cfg(feature = "test-support")]
    pub fn cache_for_test(&self) -> Option<Arc<CachingRowStore>> {
        self.cache.clone()
    }

    #[cfg(test)]
    pub(crate) fn cache_invalidator_probe(&self) -> Option<crate::cache_invalidator::InvalidatorProbe> {
        self.invalidator.as_ref().map(|runner| runner.probe())
    }

    #[cfg(test)]
    pub(crate) fn connection_probe(&self) -> std::sync::Weak<Mutex<Inner>> {
        Arc::downgrade(&self.inner)
    }

    pub(crate) fn base_row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(SqliteRowStore {
            inner: self.inner.clone(),
            encryption_config: self.config.encryption_config.clone(),
            aead_provider: Arc::new(AesGcmAeadProvider),
            tx_coord: self.tx_coord.clone(),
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

    /// Test-only count of row changes on the actual repair connection.
    #[cfg(any(test, feature = "test-support"))]
    pub fn repair_connection_total_changes(&self) -> i64 {
        self.inner.lock().unwrap().conn.query_row("SELECT total_changes()", [], |row| row.get(0))
            .expect("read the repair connection's total_changes")
    }

    /// Test-only probe of DQS behavior on the actual repair connection.
    #[cfg(any(test, feature = "test-support"))]
    pub fn repair_connection_accepts_double_quoted_strings(&self) -> bool {
        self.inner.lock().unwrap().conn.query_row(
            r#"SELECT "_pk_repair_unknown_dqs_probe""#, [], |row| row.get::<_, String>(0),
        ).is_ok()
    }

    /// Test-only (PERSISTENCEKIT_SPEC B-2c): make the `at_write`-th row, blob,
    /// audit, dataset or schema write from now (1 = the next) fail as a full
    /// disk does: any open transaction is rolled back and the write fails with
    /// SQLITE_FULL. Exists only under `cfg(test)` and the `test-support`
    /// feature.
    #[cfg(any(test, feature = "test-support"))]
    pub fn inject_disk_full(&self, at_write: usize) {
        self.inner.lock().unwrap().disk_full_at_write = Some(at_write.max(1));
    }

    /// Test-only (PERSISTENCEKIT_SPEC B-2c): make the next pre-read of an
    /// upsert with conflict columns or of an observed update fail as a full
    /// disk does: any open transaction is rolled back and the write fails with
    /// SQLITE_FULL. An update with no subscriber receiving its table does not
    /// pre-read, so it leaves the seam armed; an upsert with no conflict
    /// columns does not pre-read either, and leaves it armed too. Exists only
    /// under `cfg(test)` and the `test-support` feature.
    #[cfg(any(test, feature = "test-support"))]
    pub fn inject_disk_full_at_next_pre_read(&self) {
        self.inner.lock().unwrap().disk_full_at_pre_read = true;
    }

    /// Test-only: make the next `table_exists`, `audit_table_exists`,
    /// `has_no_tables` or `schema_ledger_version_for` (and so
    /// `current_schema_version_for`) probe fail with
    /// `BackendError`, once. `close()` stops the cache invalidator but leaves
    /// the connection usable until the storage drops, so closing cannot provoke
    /// this failure. Exists only under `cfg(test)` and `test-support`.
    #[cfg(any(test, feature = "test-support"))]
    pub fn fail_next_catalog_read_for_test(&self) {
        self.inner.lock().unwrap().fail_next_catalog_read = true;
    }

    #[cfg(any(test, feature = "test-support"))]
    pub fn set_skip_summary_sink(&self, sink: Option<Arc<dyn Fn(&str) + Send + Sync>>) {
        self.inner.lock().unwrap_or_else(std::sync::PoisonError::into_inner).skip_summary_sink = sink;
    }
}
