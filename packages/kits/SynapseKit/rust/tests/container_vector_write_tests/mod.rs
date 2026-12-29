//! A single container-vector upsert is a one-element batch. A write refused for an invalid
//! upsert or stale span generation writes no row; post-commit resident bookkeeping can still fail
//! after rows are committed.

mod batch_writes;
mod single_writes;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, atomic::{AtomicBool, AtomicI64, Ordering}};
use persistence_kit::{dataset_store::DatasetStore, inmemory::InMemoryStorage, AuditLog, BackendConfiguration, BlobStore, Column,
    EstateConfiguration, IsolationLevel, OrderClause, RowHandle, RowStore,
    SchemaDeclaration, SchemaKitRenameOutcome, SchemaLedgerVersion, Storage, StorageObserver,
    StoragePredicate, StorageResult, StorageRow, StorageTransaction, TypedValue};
use synapsekit::{ContainerVectorWrite, SynapseKitError, VectorStore};
use uuid::Uuid;

// Change the registry on the upsert's own row store to exercise the final
// generation check before the transaction can commit.
struct GenerationFlip {
    generation: AtomicI64,
    fired: AtomicBool,
}

struct FlipRows {
    inner: Arc<dyn RowStore>,
    flip: Arc<GenerationFlip>,
}

impl RowStore for FlipRows {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.inner.insert(table, values)
    }
    fn upsert(&self, table: &str, values: BTreeMap<String, TypedValue>, columns: &[String]) -> StorageResult<RowHandle> {
        let generation = self.flip.generation.load(Ordering::SeqCst);
        let target = generation >= 0 && table == "vectors"
            && values.get("model_id") == Some(&TypedValue::Text(VectorStore::container_model_id("span-m", generation, "r1")));
        let handle = self.inner.upsert(table, values, columns)?;
        if target && !self.flip.fired.swap(true, Ordering::SeqCst) {
            let count = self.inner.update("vector_generations",
                BTreeMap::from([("serving_generation".into(), TypedValue::Int(generation + 1))]),
                &StoragePredicate::Eq(Column::new("vector_generations", "model_id"), TypedValue::Text("span-m".into())))?;
            assert_eq!(count, 1, "the serving registry row must exist");
        }
        Ok(handle)
    }
    fn update(&self, table: &str, values: BTreeMap<String, TypedValue>, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.update(table, values, predicate)
    }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.delete(table, predicate)
    }
    fn query(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        self.inner.query(table, predicate, order, limit, offset)
    }
    fn query_projected(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        self.inner.query_projected(table, columns, predicate, order, limit, offset)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.inner.count(table, predicate)
    }
}

struct FlipTransaction<'a> {
    inner: &'a dyn StorageTransaction,
    flip: Arc<GenerationFlip>,
}

impl StorageTransaction for FlipTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(FlipRows { inner: self.inner.row_store(), flip: self.flip.clone() })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.inner.audit_log() }
}

struct FlipStorage {
    inner: Arc<dyn Storage>,
    flip: Arc<GenerationFlip>,
}

impl Storage for FlipStorage {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn encryption_pending(&self) -> bool { self.inner.encryption_pending() }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(FlipRows { inner: self.inner.row_store(), flip: self.flip.clone() })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.inner.observer() }
    fn dataset_store(&self) -> StorageResult<Arc<dyn DatasetStore>> { self.inner.dataset_store() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn current_schema_version_for(&self, kit: &str) -> StorageResult<i32> { self.inner.current_schema_version_for(kit) }
    fn table_exists(&self, name: &str) -> StorageResult<bool> { self.inner.table_exists(name) }
    fn has_no_tables(&self) -> StorageResult<bool> { self.inner.has_no_tables() }
    fn schema_ledger_version_for(&self, kit: &str) -> StorageResult<SchemaLedgerVersion> { self.inner.schema_ledger_version_for(kit) }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing(schema) }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> { self.inner.rename_schema_kit(old, new) }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        self.inner.transaction(isolation, &mut |txn| block(&FlipTransaction { inner: txn, flip: self.flip.clone() }))
    }
}

fn found(store: &VectorStore, generation: i64, revisions: &[(&str, &str)]) -> BTreeSet<String> {
    let admitted: HashMap<String, String> = revisions.iter().map(|(n, r)| (n.to_string(), r.to_string())).collect();
    store.nearest_containers(&[1.0, 0.0], "span-m", generation, &admitted, 10).unwrap().into_iter().map(|row| row.node_id).collect()
}
