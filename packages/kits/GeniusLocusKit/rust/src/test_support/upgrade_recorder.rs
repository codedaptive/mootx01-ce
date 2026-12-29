use persistence_kit::*;
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub(crate) struct UpgradeRecorder(pub(crate) Mutex<Vec<(String, i32)>>);

impl Storage for UpgradeRecorder {
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.0.lock().unwrap().push((schema.kit_id.clone(), schema.version));
        Ok(())
    }

    fn configuration(&self) -> &EstateConfiguration { unreachable!() }
    fn row_store(&self) -> Arc<dyn RowStore> { unreachable!() }
    fn blob_store(&self) -> Arc<dyn BlobStore> { unreachable!() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { unreachable!() }
    fn observer(&self) -> Arc<dyn StorageObserver> { unreachable!() }
    fn open(&self, _: &SchemaDeclaration) -> StorageResult<()> { unreachable!() }
    fn close(&self) -> StorageResult<()> { unreachable!() }
    fn current_schema_version(&self) -> StorageResult<i32> { unreachable!() }
    fn has_no_tables(&self) -> StorageResult<bool> { unreachable!() }
    fn rename_schema_kit(&self, _: &str, _: &str) -> StorageResult<SchemaKitRenameOutcome> { unreachable!() }
    fn migrate(&self, _: &SchemaDeclaration) -> StorageResult<()> { unreachable!() }
    fn transaction(
        &self,
        _: IsolationLevel,
        _: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> { unreachable!() }
}
