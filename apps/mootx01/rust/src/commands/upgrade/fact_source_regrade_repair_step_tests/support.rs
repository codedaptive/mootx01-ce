//! Fixtures shared by the tests in `fact_source_regrade_repair_step_tests`.

use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};
use persistence_kit::{Column, StoragePredicate, TypedValue};

pub(super) const FACT: &str = "00000000-0000-4000-8000-0000000fa001";
pub(super) const ACTIVE: &str = "00000000-0000-4000-8000-0000000fa002";
pub(super) const FLOORED: &str = "00000000-0000-4000-8000-0000000fa003";

/// A fresh connection to the fixture file.
pub(super) fn sqlite(path: &std::path::Path) -> persistence_kit::sqlite::SqliteStorage {
    persistence_kit::sqlite::SqliteStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.display().to_string(), busy_timeout_secs: 5.0 },
    )).unwrap()
}

/// A fixture fact's stored adjective bitmap.
pub(super) fn stored_adjective(path: &std::path::Path, id: &str) -> i64 { stored_bits(path, id, "adjectiveBitmap") }

/// A fixture fact's stored `column` bitmap.
pub(super) fn stored_bits(path: &std::path::Path, id: &str, column: &str) -> i64 {
    let storage = sqlite(path);
    locus_kit::schema::open_current(&storage, false).unwrap();
    let rows = storage.row_store().query("kg_facts",
        Some(&StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(id.into()))), &[], Some(1), None).unwrap();
    let _ = storage.close();
    match rows.first().and_then(|row| row.get(column)) {
        Some(TypedValue::Bitmap(value)) | Some(TypedValue::Int(value)) => *value,
        _ => -1,
    }
}

// The storage traits are named by path below, not imported: importing
// `StorageTransaction` makes `row_store`, `blob_store` and `audit_log`
// ambiguous on `SqliteStorage` in every call in this module.
use persistence_kit::{IsolationLevel, SchemaDeclaration, SchemaKitRenameOutcome, StorageError, StorageResult};
use std::sync::Arc;

/// A `Storage` for the failure test. Each required method forwards to a real
/// SQLite estate; `transaction` alone fails, with `BackendError` carrying
/// `cause`, and never runs its block. The repair opens the estate and then
/// makes its first transaction, so that transaction is the one injected
/// fault, and it writes nothing.
pub(super) struct TransactionFaultStorage {
    pub(super) inner: persistence_kit::sqlite::SqliteStorage,
    pub(super) cause: String,
}

impl Storage for TransactionFaultStorage {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn encryption_pending(&self) -> bool { self.inner.encryption_pending() }
    fn row_store(&self) -> Arc<dyn persistence_kit::RowStore> { self.inner.row_store() }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn persistence_kit::StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> {
        self.inner.current_schema_version_for(kit_id)
    }
    fn rename_schema_kit(&self, old_kit_id: &str, new_kit_id: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old_kit_id, new_kit_id)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn transaction(
        &self,
        _isolation: IsolationLevel,
        _block: &mut dyn FnMut(&dyn persistence_kit::StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        Err(StorageError::BackendError { underlying: self.cause.clone() })
    }
}
