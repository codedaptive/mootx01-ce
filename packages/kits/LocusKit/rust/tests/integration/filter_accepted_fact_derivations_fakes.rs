use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering}};
use locus_kit::error::LocusKitError;
use locus_kit::fact_derivation_acceptance_source::{FactDerivationAcceptancePointer, FactDerivationAcceptanceSource};
use persistence_kit::*;
use persistence_kit::schema::SchemaDeclaration;

pub struct CountingStorage { pub base: Arc<dyn Storage>, pub calls: Arc<AtomicUsize> }
struct CountingRows { base: Arc<dyn RowStore>, calls: Arc<AtomicUsize> }
impl RowStore for CountingRows {
    fn insert(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { self.base.insert(t, v) }
    fn upsert(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> { self.base.upsert(t, v, c) }
    fn update(&self, t: &str, v: BTreeMap<String, TypedValue>, p: &StoragePredicate) -> StorageResult<usize> { self.base.update(t, v, p) }
    fn delete(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> { self.base.delete(t, p) }
    fn count(&self, t: &str, p: Option<&StoragePredicate>) -> StorageResult<usize> { self.calls.fetch_add(1, Ordering::SeqCst); self.base.count(t, p) }
    fn query(&self, t: &str, p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>) -> StorageResult<Vec<StorageRow>> { self.calls.fetch_add(1, Ordering::SeqCst); self.base.query(t, p, o, l, f) }
    fn query_projected(&self, t: &str, c: &[&str], p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>) -> StorageResult<Vec<StorageRow>> { self.calls.fetch_add(1, Ordering::SeqCst); self.base.query_projected(t, c, p, o, l, f) }
}
impl Storage for CountingStorage {
    fn configuration(&self) -> &EstateConfiguration { self.base.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> { Arc::new(CountingRows { base: self.base.row_store(), calls: self.calls.clone() }) }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.base.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.base.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.base.observer() }
    fn open(&self, s: &SchemaDeclaration) -> StorageResult<()> { self.base.open(s) }
    fn close(&self) -> StorageResult<()> { self.base.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.base.current_schema_version() }
    fn current_schema_version_for(&self, k: &str) -> StorageResult<i32> { self.base.current_schema_version_for(k) }
    fn table_exists(&self, n: &str) -> StorageResult<bool> { self.base.table_exists(n) }
    fn has_no_tables(&self) -> StorageResult<bool> { self.base.has_no_tables() }
    fn database_has_user_tables(&self) -> StorageResult<bool> { self.base.database_has_user_tables() }
    fn open_existing_for_upgrade(&self, s: &SchemaDeclaration) -> StorageResult<()> { self.base.open_existing_for_upgrade(s) }
    fn rename_schema_kit(&self, a: &str, b: &str) -> StorageResult<SchemaKitRenameOutcome> { self.base.rename_schema_kit(a, b) }
    fn migrate(&self, s: &SchemaDeclaration) -> StorageResult<()> { self.base.migrate(s) }
    fn transaction(&self, i: IsolationLevel, f: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> { self.base.transaction(i, f) }
}

pub struct Source { pub calls: AtomicUsize, pub asked: Mutex<Vec<String>>, pub pointers: BTreeMap<String, FactDerivationAcceptancePointer> }
impl FactDerivationAcceptanceSource for Source {
    fn carries_binding_protocol_by_estate_format(&self) -> Result<bool, LocusKitError> { Ok(true) }
    fn acceptance_pointer(&self, work: &str) -> Result<Option<FactDerivationAcceptancePointer>, LocusKitError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.asked.lock().unwrap().push(work.to_string());
        Ok(self.pointers.get(work).cloned())
    }
}
pub struct ErrorOrderSource { pub failing_work: Option<&'static str> }
impl FactDerivationAcceptanceSource for ErrorOrderSource {
    fn carries_binding_protocol_by_estate_format(&self) -> Result<bool, LocusKitError> { Ok(true) }
    fn acceptance_pointer(&self, work: &str) -> Result<Option<FactDerivationAcceptancePointer>, LocusKitError> {
        if self.failing_work == Some(work) {
            return Err(LocusKitError::DatabaseUnavailable(format!("acceptance failed for {work}")));
        }
        let label = work.strip_prefix("work-").unwrap();
        Ok(Some(FactDerivationAcceptancePointer::new(format!("result-{label}"), format!("revision-{label}"))))
    }
}
