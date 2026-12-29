//! `TapStorage`: the storage decorator that forwards a real backend and wraps its row stores.

use super::*;

// MARK: - Storage decorator

pub(super) struct TapStorage {
    pub(super) inner: Arc<dyn Storage>,
    pub(super) tap: Arc<Tap>,
    pub(super) gate: Arc<HeldObserver>,
}

pub(super) struct TapTransaction<'a> {
    pub(super) base: &'a dyn StorageTransaction,
    pub(super) rows: Arc<dyn RowStore>,
}

impl StorageTransaction for TapTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> {
        self.rows.clone()
    }

    fn blob_store(&self) -> Arc<dyn BlobStore> {
        self.base.blob_store()
    }

    fn audit_log(&self) -> Arc<dyn AuditLog> {
        self.base.audit_log()
    }
}

impl Storage for TapStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }

    fn encryption_pending(&self) -> bool {
        self.inner.encryption_pending()
    }

    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(TapRows {
            inner: self.inner.row_store(),
            tap: self.tap.clone(),
            scope: Scope::Plain,
            gate: self.gate.clone(),
        })
    }

    fn blob_store(&self) -> Arc<dyn BlobStore> {
        self.inner.blob_store()
    }

    fn audit_log(&self) -> Arc<dyn AuditLog> {
        self.inner.audit_log()
    }

    fn observer(&self) -> Arc<dyn StorageObserver> {
        self.gate.clone()
    }

    fn dataset_store(&self) -> StorageResult<Arc<dyn DatasetStore>> {
        self.inner.dataset_store()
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

    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        self.inner.table_exists(name)
    }

    fn has_no_tables(&self) -> StorageResult<bool> {
        self.inner.has_no_tables()
    }

    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion> {
        self.inner.schema_ledger_version_for(kit_id)
    }

    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open_existing(schema)
    }

    fn rename_schema_kit(&self, old_kit_id: &str, new_kit_id: &str) -> StorageResult<SchemaKitRenameOutcome> {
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
        let worker = on_worker();
        let outcome = self.inner.transaction(isolation, &mut |txn| {
            let rows: Arc<dyn RowStore> = Arc::new(TapRows {
                inner: txn.row_store(),
                tap: self.tap.clone(),
                scope: Scope::Transaction,
                gate: self.gate.clone(),
            });
            block(&TapTransaction { base: txn, rows })?;
            let hook = if worker { None } else { self.tap.before_commit.lock().expect("hook lock").take() };
            hook.map_or(Ok(()), |hook| hook())
        });
        self.gate.pump();
        outcome?;
        let hook = if worker { None } else { self.tap.after_commit.lock().expect("hook lock").take() };
        if let Some(hook) = hook {
            hook();
        }
        Ok(())
    }
}
