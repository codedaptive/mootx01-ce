// codechi:test rit
// The duty's retired-fact sweep moves past a holder whose delete keeps
// failing, over a storage whose span-row delete fails for one item.
// Past 150 lines: its one test needs the stuck-delete fake (a full `RowStore` and `Storage` impl),
// which no other piece uses.

use std::collections::BTreeMap;
use std::sync::Arc;

use persistence_kit::audit_log::AuditLog;
use persistence_kit::blob_store::BlobStore;
use persistence_kit::error::{StorageError, StorageResult};
use persistence_kit::observer::StorageObserver;
use persistence_kit::predicate::{OrderClause, StoragePredicate};
use persistence_kit::row_store::RowStore;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::storage::{
    EstateConfiguration, IsolationLevel, SchemaKitRenameOutcome, Storage, StorageTransaction,
};
use persistence_kit::types::{RowHandle, StorageRow, TypedValue};
use synapsekit::VectorStore;

use super::support::{file, provision, rows, stored_fact, StubEncoder, MODEL_ID, NOW};

/// A row store whose span-row delete fails for one item and forwards every
/// other call: a `vectors` delete whose predicate names `stuck` as its
/// `item_id` returns an error. Twin of the Swift `StuckDeleteRowStore`.
struct StuckDeleteRowStore {
    inner: Arc<dyn RowStore>,
    stuck: String,
}

impl StuckDeleteRowStore {
    fn names_stuck(&self, predicate: &StoragePredicate) -> bool {
        match predicate {
            StoragePredicate::And(clauses) => clauses.iter().any(|c| self.names_stuck(c)),
            StoragePredicate::Eq(column, TypedValue::Text(value)) => {
                column.name == "item_id" && *value == self.stuck
            }
            _ => false,
        }
    }
}

impl RowStore for StuckDeleteRowStore {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.inner.insert(table, values)
    }
    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        self.inner.upsert(table, values, conflict_columns)
    }
    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        self.inner.update(table, values, predicate)
    }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        if table == "vectors" && self.names_stuck(predicate) {
            return Err(StorageError::BackendUnavailable { reason: "stuck delete".to_string() });
        }
        self.inner.delete(table, predicate)
    }
    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.inner.query(table, predicate, order_by, limit, offset)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.inner.count(table, predicate)
    }
}

/// The estate's storage, except that its row store is a
/// `StuckDeleteRowStore`. A vector store over it deletes every item's span
/// rows but `stuck`'s.
struct StuckDeleteStorage {
    inner: Arc<dyn Storage>,
    stuck: String,
}

impl Storage for StuckDeleteStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(StuckDeleteRowStore { inner: self.inner.row_store(), stuck: self.stuck.clone() })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> {
        self.inner.blob_store()
    }
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        self.inner.audit_log()
    }
    fn observer(&self) -> Arc<dyn StorageObserver> {
        self.inner.observer()
    }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open(schema)
    }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open_existing(schema)
    }
    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        self.inner.table_exists(name)
    }
    fn has_no_tables(&self) -> StorageResult<bool> { self.inner.has_no_tables() }
    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<persistence_kit::SchemaLedgerVersion> {
        self.inner.schema_ledger_version_for(kit_id)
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
        self.inner.transaction(isolation, block)
    }
}

/// The duty's retired-fact sweep reads after a per-estate cursor, so a
/// holder whose delete always fails at the lowest id does not stop the next
/// holder being swept, and the cursor wraps back to it.
#[test]
fn a_stuck_holder_does_not_stop_the_next_one() {
    let (mut coord, h, store, storage) = provision();
    coord.register_span_encoder(&h, Arc::new(StubEncoder::new()));
    file(&coord, &h, "fact-a-stuck", "alpha project", "the beta team");
    file(&coord, &h, "fact-b-swept", "alpha project", "the beta team");
    // Retire both through the store, which cannot reach the vector store,
    // so both stay holders for the sweep.
    for id in ["fact-a-stuck", "fact-b-swept"] {
        coord.estate_for(&h).unwrap().withdraw_kg_fact(id, "test", None, NOW).expect("withdraw");
    }
    assert_eq!(coord.estate_for(&h).unwrap().count_retired_fact_vector_holders().unwrap(), 2);
    let stuck_store =
        VectorStore::new(Arc::new(StuckDeleteStorage { inner: storage, stuck: "fact-a-stuck".to_string() }), None);

    let first = coord.run_fact_vector_batch(&h, Some(&StubEncoder::new()), &stuck_store, 1, NOW).expect("batch 1");
    assert_eq!((first.reclaimed, first.failed), (0, 1), "the lowest holder's delete fails");
    let second = coord.run_fact_vector_batch(&h, Some(&StubEncoder::new()), &stuck_store, 1, NOW).expect("batch 2");
    assert_eq!((second.reclaimed, second.failed), (1, 0), "the next holder is swept");
    assert!(rows(&store, "fact-b-swept", MODEL_ID).is_empty());
    assert!(!stored_fact(&coord, &h, "fact-b-swept").is_fact_vectors_indexed());

    let third = coord.run_fact_vector_batch(&h, Some(&StubEncoder::new()), &stuck_store, 1, NOW).expect("batch 3");
    assert_eq!((third.reclaimed, third.failed), (0, 1), "the cursor wrapped to the stuck holder");
    assert_eq!(rows(&store, "fact-a-stuck", MODEL_ID).len(), 2, "its rows are still there");
    assert!(stored_fact(&coord, &h, "fact-a-stuck").is_fact_vectors_indexed(), "it stays a holder");
}
