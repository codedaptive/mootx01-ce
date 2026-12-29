// codechi:test rit
// An open handle whose `encoder_models` read fails keeps the lane off, with
// the storage fake that scripts the failing registry read.
// Past 150 lines: the two fakes forward every Storage and RowStore method.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use genius_locus_kit::{DrainStatus, EstateCoordinator};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::audit_log::AuditLog;
use persistence_kit::blob_store::BlobStore;
use persistence_kit::error::{StorageError, StorageResult};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::observer::StorageObserver;
use persistence_kit::predicate::{OrderClause, StoragePredicate};
use persistence_kit::row_store::RowStore;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::storage::{
    EstateConfiguration, IsolationLevel, SchemaKitRenameOutcome, Storage, StorageTransaction,
};
use persistence_kit::types::{RowHandle, StorageRow, TypedValue};
use uuid::Uuid;

use super::support::{lane, requested_since, SpyResolver, NOW};

/// An open handle whose `encoder_models` read fails: activation requests no
/// model and registers no encoder, and both lanes read
/// `encoder off: active encoder record unreadable`. Twin of Swift
/// `EncoderLaneOffTests.unreadableRegistryKeepsTheLaneOff`.
#[test]
fn unreadable_registry_keeps_the_lane_off() {
    let calls = Arc::new(Mutex::new(Vec::<String>::new()));
    let failing = Arc::new(AtomicBool::new(false));
    let inner = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let drawer_store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&inner), NOW, None).unwrap());
    // Registered through `open_estate_directly`, the path that takes the
    // retained storage as an argument, the wrapper is the storage the
    // coordinator's own registry read goes through. The registry holds no
    // row; with the switch failing, the read errors instead of answering none.
    let scripted: Arc<dyn Storage> =
        Arc::new(FailingRegistryStorage { inner: inner as Arc<dyn Storage>, failing: Arc::clone(&failing) });
    let estate = Estate::open(drawer_store, OwnerCredentials::new("encoder-unreadable")).expect("Estate::open");
    let mut coord = EstateCoordinator::new();
    coord.set_model_directory_resolver(Box::new(SpyResolver(Arc::clone(&calls))));
    let handle = coord.open_estate_directly(estate, scripted, 1, 10).expect("open_estate_directly");
    coord
        .provision_embedding_provider(&handle, EstateCoordinator::ENCODER_PROVIDER_ID)
        .expect("provider");
    assert_eq!(
        lane(&coord, &handle, DrainStatus::SPAN_ENCODE_NAME).detail.as_deref(),
        Some("encoder off: no active encoder recorded"),
        "readable and empty before the switch fails"
    );
    let requested_before = calls.lock().unwrap().len();

    failing.store(true, Ordering::SeqCst);
    coord.activate_span_encoder(&handle, false);
    let requested = requested_since(&calls, requested_before);
    assert!(requested.is_empty(), "an unreadable registry requests no model, got {requested:?}");
    assert!(coord.registered_span_encoder(&handle).is_none());
    assert_eq!(
        lane(&coord, &handle, DrainStatus::SPAN_ENCODE_NAME).detail.as_deref(),
        Some("encoder off: active encoder record unreadable")
    );
    assert_eq!(
        lane(&coord, &handle, DrainStatus::FACT_VECTORS_NAME).detail.as_deref(),
        Some("encoder off: active encoder record unreadable")
    );
    coord.close(&handle).expect("close");
}

/// A row store whose `encoder_models` reads fail while `failing` is set and
/// which forwards every other call. Twin of the Swift
/// `FailingRegistryRowStore`.
struct FailingRegistryRowStore {
    inner: Arc<dyn RowStore>,
    failing: Arc<AtomicBool>,
}

impl RowStore for FailingRegistryRowStore {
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
        if table == "encoder_models" && self.failing.load(Ordering::SeqCst) {
            return Err(StorageError::BackendUnavailable { reason: "encoder registry unreadable".to_string() });
        }
        self.inner.query(table, predicate, order_by, limit, offset)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.inner.count(table, predicate)
    }
}

/// An estate storage whose row store is a `FailingRegistryRowStore`. Twin of
/// the Swift `FailingRegistryStorage`.
struct FailingRegistryStorage {
    inner: Arc<dyn Storage>,
    failing: Arc<AtomicBool>,
}

impl Storage for FailingRegistryStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(FailingRegistryRowStore { inner: self.inner.row_store(), failing: Arc::clone(&self.failing) })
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
