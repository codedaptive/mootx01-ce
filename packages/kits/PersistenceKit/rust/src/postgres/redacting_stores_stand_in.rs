use super::*;
use crate::{BlobKey, GroupKey, RowGroupCount};
use std::collections::HashSet;

pub(super) struct SecretFailingStore {
    pub(super) underlying: String,
}

impl SecretFailingStore {
    fn fail<T>(&self) -> StorageResult<T> {
        Err(StorageError::BackendError { underlying: self.underlying.clone() })
    }
}

impl RowStore for SecretFailingStore {
    fn insert(&self, _: &str, _: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.fail()
    }
    fn upsert(&self, _: &str, _: BTreeMap<String, TypedValue>, _: &[String]) -> StorageResult<RowHandle> {
        self.fail()
    }
    fn update(&self, _: &str, _: BTreeMap<String, TypedValue>, _: &StoragePredicate) -> StorageResult<usize> {
        self.fail()
    }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> {
        self.fail()
    }
    fn query(
        &self,
        _: &str,
        _: Option<&StoragePredicate>,
        _: &[OrderClause],
        _: Option<usize>,
        _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.fail()
    }
    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.fail()
    }
    fn count_grouped(&self, _: &str, _: &GroupKey, _: Option<&StoragePredicate>) -> StorageResult<Vec<RowGroupCount>> {
        self.fail()
    }
}

impl BlobStore for SecretFailingStore {
    fn put(&self, _: &str, _: &[u8]) -> StorageResult<()> {
        self.fail()
    }
    fn get(&self, _: &str) -> StorageResult<Option<Vec<u8>>> {
        self.fail()
    }
    fn delete(&self, _: &str) -> StorageResult<()> {
        self.fail()
    }
    fn exists(&self, _: &str) -> StorageResult<bool> {
        self.fail()
    }
    fn size(&self, _: &str) -> StorageResult<Option<usize>> {
        self.fail()
    }
    fn list_keys(&self) -> StorageResult<Vec<BlobKey>> {
        self.fail()
    }
}

impl AuditLog for SecretFailingStore {
    fn append(&self, _: AuditEvent) -> StorageResult<()> {
        self.fail()
    }
    fn append_batch(&self, _: Vec<AuditEvent>) -> StorageResult<()> {
        self.fail()
    }
    fn iterate(&self, _: Option<HLC>, _: Option<RowKey>, _: usize) -> StorageResult<Vec<AuditEvent>> {
        self.fail()
    }
    fn events_for_row(&self, _: RowKey) -> StorageResult<Vec<AuditEvent>> {
        self.fail()
    }
    fn row_ids_with_audit_verbs(&self, _: &[RowKey], _: &[&str]) -> StorageResult<HashSet<RowKey>> {
        self.fail()
    }
    fn count(&self) -> StorageResult<usize> {
        self.fail()
    }
}

impl DatasetStore for SecretFailingStore {
    fn create_dataset(&self, _: Uuid, _: &DatasetSchema, _: &[DatasetIndexDeclaration]) -> StorageResult<()> {
        self.fail()
    }
    fn append_rows(&self, _: Uuid, _: &[BTreeMap<String, TypedValue>]) -> StorageResult<()> {
        self.fail()
    }
    fn query_rows(
        &self,
        _: Uuid,
        _: Option<&StoragePredicate>,
        _: &[OrderClause],
        _: Option<usize>,
        _: Option<usize>,
        _: Option<&[String]>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.fail()
    }
    fn column_stats(&self, _: Uuid, _: &str) -> StorageResult<DatasetColumnStats> {
        self.fail()
    }
    fn drop_dataset(&self, _: Uuid) -> StorageResult<()> {
        self.fail()
    }
}
