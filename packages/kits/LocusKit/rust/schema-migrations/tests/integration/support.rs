pub(super) use crate::historical::{historical_schema, insert_row, upgrade};
use persistence_kit::*;
use std::collections::BTreeMap;
use std::sync::Arc;
use uuid::Uuid;

pub fn sqlite(path: &str) -> SqliteStorage {
    SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: path.into(), busy_timeout_secs: 5.0,
    })).unwrap()
}

pub fn insert_manifest(storage: &dyn Storage) {
    storage.row_store().insert("manifest", BTreeMap::from([
        ("key".into(), TypedValue::Text("estate_uuid".into())),
        ("value".into(), TypedValue::Text("00000000-0000-4000-8000-000000000001".into())),
    ])).unwrap();
}

pub(super) struct FailingStorage<'a>(pub(super) &'a dyn Storage);

impl Storage for FailingStorage<'_> {
    fn configuration(&self) -> &EstateConfiguration { self.0.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> { self.0.row_store() }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.0.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.0.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.0.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.0.open(schema) }
    fn close(&self) -> StorageResult<()> { self.0.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.0.current_schema_version() }
    fn current_schema_version_for(&self, kit: &str) -> StorageResult<i32> { self.0.current_schema_version_for(kit) }
    fn has_no_tables(&self) -> StorageResult<bool> { self.0.has_no_tables() }
    fn schema_ladder_base(&self) -> Option<SchemaLadderBase<'_>> { self.0.schema_ladder_base() }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.0.open_existing_for_upgrade(schema) }
    fn database_has_user_tables(&self) -> StorageResult<bool> { self.0.database_has_user_tables() }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.0.rename_schema_kit(old, new)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.0.migrate(schema) }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        self.0.transaction(isolation, &mut |txn| block(&FailingTransaction(txn)))
    }
}

struct FailingTransaction<'a>(&'a dyn StorageTransaction);

impl StorageTransaction for FailingTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> { Arc::new(FailingRows(self.0.row_store())) }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.0.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.0.audit_log() }
}

struct FailingRows(Arc<dyn RowStore>);

impl RowStore for FailingRows {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.0.insert(table, values)
    }
    fn upsert(&self, table: &str, values: BTreeMap<String, TypedValue>, columns: &[String]) -> StorageResult<RowHandle> {
        self.0.upsert(table, values, columns)
    }
    fn update(&self, table: &str, values: BTreeMap<String, TypedValue>, predicate: &StoragePredicate) -> StorageResult<usize> {
        if table == "kg_facts" {
            return Err(StorageError::ConstraintViolation { detail: "identity update refused".into() });
        }
        self.0.update(table, values, predicate)
    }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.0.delete(table, predicate)
    }
    fn query(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        self.0.query(table, predicate, order, limit, offset)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.0.count(table, predicate)
    }
    fn query_skip_corrupt(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.0.query_skip_corrupt(table, predicate, order, limit, offset)
    }
}
