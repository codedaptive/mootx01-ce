// counting_storage.rs: a test-only `Storage` wrapper whose row store reports
// every read of the `drawers` table to a `DrawerReads`, shared by the lib tests
// and the tests/ program.

use std::collections::BTreeMap;
use std::sync::Arc;

use persistence_kit::error::StorageResult;
use persistence_kit::{EstateConfiguration, IsolationLevel, OrderClause, RowHandle, RowStore, SchemaDeclaration,
    SchemaKitRenameOutcome, Storage, StorageObserver, StoragePredicate, StorageRow, StorageTransaction, TypedValue};

use super::DrawerReads;

pub struct CountingStorage { pub inner: Arc<dyn Storage>, pub reads: Arc<DrawerReads> }
impl Storage for CountingStorage {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> { Arc::new(CountingRows { base: self.inner.row_store(), reads: self.reads.clone() }) }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing(schema) }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing_for_upgrade(schema) }
    fn table_exists(&self, name: &str) -> StorageResult<bool> { self.inner.table_exists(name) }
    fn has_no_tables(&self) -> StorageResult<bool> { self.inner.has_no_tables() }
    fn database_has_user_tables(&self) -> StorageResult<bool> { self.inner.database_has_user_tables() }
    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<persistence_kit::SchemaLedgerVersion> { self.inner.schema_ledger_version_for(kit_id) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> { self.inner.current_schema_version_for(kit_id) }
    fn rename_schema_kit(&self, old_kit_id: &str, new_kit_id: &str) -> StorageResult<SchemaKitRenameOutcome> { self.inner.rename_schema_kit(old_kit_id, new_kit_id) }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        self.inner.transaction(isolation, block)
    }
}

struct CountingRows { base: Arc<dyn RowStore>, reads: Arc<DrawerReads> }
impl RowStore for CountingRows {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { self.base.insert(table, values) }
    fn upsert(&self, table: &str, values: BTreeMap<String, TypedValue>, conflicts: &[String]) -> StorageResult<RowHandle> { self.base.upsert(table, values, conflicts) }
    fn update(&self, table: &str, values: BTreeMap<String, TypedValue>, predicate: &StoragePredicate) -> StorageResult<usize> { self.base.update(table, values, predicate) }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> { self.base.delete(table, predicate) }
    fn insert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { self.base.insert_sync(table, values) }
    fn upsert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>, conflicts: &[String]) -> StorageResult<RowHandle> { self.base.upsert_sync(table, values, conflicts) }
    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> { self.base.delete_sync(table, predicate) }
    fn query(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        let rows = self.base.query(table, predicate, order, limit, offset)?; self.reads.record(table, rows.len()); Ok(rows)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> { self.base.count(table, predicate) }
    fn query_projected(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        let rows = self.base.query_projected(table, columns, predicate, order, limit, offset)?; self.reads.record(table, rows.len()); Ok(rows)
    }
    fn query_skip_corrupt(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> {
        let rows = self.base.query_skip_corrupt(table, predicate, order, limit, offset)?; self.reads.record(table, rows.0.len()); Ok(rows)
    }
    fn query_projected_skip_corrupt(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> {
        let rows = self.base.query_projected_skip_corrupt(table, columns, predicate, order, limit, offset)?; self.reads.record(table, rows.0.len()); Ok(rows)
    }
    fn query_as_of(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>, as_of: Option<substrate_types::AsOfCoordinate>) -> StorageResult<Vec<StorageRow>> {
        let rows = self.base.query_as_of(table, predicate, order, limit, offset, as_of)?; self.reads.record(table, rows.len()); Ok(rows)
    }
    fn query_projected_as_of(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>, as_of: Option<substrate_types::AsOfCoordinate>) -> StorageResult<Vec<StorageRow>> {
        let rows = self.base.query_projected_as_of(table, columns, predicate, order, limit, offset, as_of)?; self.reads.record(table, rows.len()); Ok(rows)
    }
    fn query_skip_corrupt_as_of(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>, as_of: Option<substrate_types::AsOfCoordinate>) -> StorageResult<(Vec<StorageRow>, usize)> {
        let rows = self.base.query_skip_corrupt_as_of(table, predicate, order, limit, offset, as_of)?; self.reads.record(table, rows.0.len()); Ok(rows)
    }
}
