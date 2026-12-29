// Past 150 lines: the failing-tombstone fake is one full `RowStore` and `Storage` impl, which the
// read-failure pieces share.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use corpus_kit::corpus::EmbeddingModelConfig;
use corpus_kit::index_state_operational::INDEX_BIT_REMOVED;
use genius_locus_kit::coordinator::{EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
use genius_locus_kit::handle::EstateHandle;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::audit_log::AuditLog;
use persistence_kit::blob_store::BlobStore;
use persistence_kit::error::{StorageError, StorageResult};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::observer::StorageObserver;
use persistence_kit::predicate::{OrderClause, StoragePredicate};
use persistence_kit::row_store::RowStore;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::storage::{EstateConfiguration, IsolationLevel, SchemaKitRenameOutcome, Storage, StorageTransaction};
use persistence_kit::types::{RowHandle, StorageRow, TypedValue};
use uuid::Uuid;

use super::support::NOW;

// MARK: - Failure rule

/// Which CorpusKit tombstone reads fail. A test arms one plan, runs one recall,
/// and disarms. `Nth(n)` fails only the n-th tombstone read after arming
/// (1-based), so one filter's read fails while the others run. `AllExcept(n)`
/// fails every read except the n-th.
#[derive(Clone, Copy, Default)]
pub(super) enum Fault {
    #[default]
    Off,
    All,
    Nth(usize),
    AllExcept(usize),
}

/// The failure plan a fixture is armed with. Reads are counted from `arm`, so
/// `seen` gives the number of tombstone reads the recall issued.
#[derive(Default)]
pub(super) struct TombstoneFault {
    plan: Mutex<Fault>,
    seen: AtomicUsize,
}

impl TombstoneFault {
    pub(super) fn arm(&self, fault: Fault) {
        self.seen.store(0, Ordering::SeqCst);
        *self.plan.lock().expect("fault plan") = fault;
    }

    pub(super) fn disarm(&self) {
        *self.plan.lock().expect("fault plan") = Fault::Off;
    }

    /// Tombstone reads counted since the last `arm`, failed or not.
    pub(super) fn seen(&self) -> usize {
        self.seen.load(Ordering::SeqCst)
    }

    /// Counts one tombstone read and reports whether the plan fails it.
    fn fails_next_read(&self) -> bool {
        let plan = *self.plan.lock().expect("fault plan");
        if matches!(plan, Fault::Off) {
            return false;
        }
        let nth = self.seen.fetch_add(1, Ordering::SeqCst) + 1;
        match plan {
            Fault::Off => false,
            Fault::All => true,
            Fault::Nth(n) => nth == n,
            Fault::AllExcept(n) => nth != n,
        }
    }
}

/// A row store that fails CorpusKit's tombstone reads as its plan directs and
/// forwards every other call. Those reads are
/// `CorpusIndexStateStore::removed_content_ids`: a batched `corpus_index_state`
/// query with `BitmaskAll` on the removed bit. The tombstone checks in `state`
/// and `soft_remove` use other predicates, so they are never counted or failed.
struct FailingTombstoneRowStore {
    inner: Arc<dyn RowStore>,
    fault: Arc<TombstoneFault>,
}

impl FailingTombstoneRowStore {
    fn names_removed_bit(predicate: &StoragePredicate) -> bool {
        match predicate {
            StoragePredicate::And(clauses) => clauses.iter().any(Self::names_removed_bit),
            StoragePredicate::BitmaskAll { column, mask } => {
                column.table == "corpus_index_state" && *mask == INDEX_BIT_REMOVED
            }
            _ => false,
        }
    }
}

impl RowStore for FailingTombstoneRowStore {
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
        if predicate.is_some_and(Self::names_removed_bit) && self.fault.fails_next_read() {
            return Err(StorageError::BackendUnavailable {
                reason: "corpus tombstone read: injected failure".to_string(),
            });
        }
        self.inner.query(table, predicate, order_by, limit, offset)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.inner.count(table, predicate)
    }
}

/// The estate's storage with a `FailingTombstoneRowStore` as its row store.
struct FailingTombstoneStorage {
    inner: Arc<dyn Storage>,
    fault: Arc<TombstoneFault>,
}

impl Storage for FailingTombstoneStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(FailingTombstoneRowStore { inner: self.inner.row_store(), fault: Arc::clone(&self.fault) })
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

/// A provisioned `Glk` estate whose index state reads through a
/// `FailingTombstoneStorage`. The fault matches only the `corpus_index_state`
/// removed-bit query, so only the tombstone read can fail. The returned plan
/// arms the failure.
pub(super) fn provision_glk_estate_with_failing_tombstones() -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>, Arc<TombstoneFault>) {
    let plain = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = crate::new_database::new_database(plain.as_ref());
    let armed = Arc::new(TombstoneFault::default());
    let storage: Arc<dyn Storage> = Arc::new(FailingTombstoneStorage {
        inner: plain,
        fault: Arc::clone(&armed),
    });
    // The drawer store sits on the same wrapper, so provision sees one storage
    // (`Arc::ptr_eq` with `store.storage()`), the source the token proves new.
    // LocusKit never reads `corpus_index_state`, so the wrapper's fault still
    // reaches only GLK's tombstone reads.
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_dyn_storage(Arc::clone(&storage), NOW, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let params = EstateProvisionParams {
        estate_name: "Recall Tombstone Failure Estate".to_string(),
        kind: EstateKind::Glk,
        zoom_window_low: 1,
        zoom_window_high: 10,
        framework_profile: "KnowledgeWork".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    };
    let handle = coord
        .provision(
            new_database,
            store,
            Arc::clone(&storage),
            None,
            OwnerCredentials::new("owner-tombstone-failure"),
            params,
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision GLK estate");
    (coord, handle, storage, armed)
}
