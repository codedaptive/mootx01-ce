//! Shared fixtures for the audited tunnel tests: the native stores, tunnel
//! builders, row and audit readers, the finish observer, and the fault wrapper
//! (`RefusingStorage` with its transaction view, audit log and row store). Over
//! 150 lines: it is the folder's one support file, and the wrapper layers are
//! whole trait impls.

use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::source_mutation::{SourceMutationObserver, SourceMutationSession};
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelKind;
use persistence_kit::audit_log::{AuditEvent, AuditLog};
use persistence_kit::blob_store::BlobStore;
use persistence_kit::error::{StorageError, StorageResult};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::observer::StorageObserver;
use persistence_kit::row_key_derivation::deterministic_row_key;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::storage::{SchemaKitRenameOutcome, StorageTransaction};
use persistence_kit::types::RowKey;
use persistence_kit::*;
use substrate_types::hlc::{HLCGenerator, HLC};
use substrate_types::AsOfCoordinate;
use uuid::Uuid;
use crate::scratch::ScratchDir;

/// 2023-11-14T22:13:20Z in epoch milliseconds, the time origin of these tests.
pub(super) const NOW: i64 = 1_700_000_000_000;

/// Node id of the injected HLC generator.
pub(super) const HLC_NODE: i32 = 7;

#[derive(Debug, Clone, Copy)]
pub(super) enum Backend {
    InMemory,
    Sqlite,
}

pub(super) const BACKENDS: [Backend; 2] = [Backend::InMemory, Backend::Sqlite];

pub(super) fn refused<T>(reason: &str) -> StorageResult<T> {
    Err(StorageError::BackendUnavailable { reason: reason.to_string() })
}

/// An open store on one backend. The field order is drop order: the store closes
/// before `_scratch` removes the directory that holds the SQLite file.
pub(super) struct Open {
    pub(super) store: Arc<dyn DrawerStore>,
    pub(super) _scratch: ScratchDir,
}

pub(super) fn open(backend: Backend) -> Open {
    let scratch = ScratchDir::new("tunnel-audit");
    let path = scratch.file("tunnel_audit.sqlite");
    let hlc = Some(HLCGenerator::new(HLC_NODE));
    let store: Arc<dyn DrawerStore> = match backend {
        Backend::InMemory => Arc::new(InMemoryDrawerStore::new(NOW, hlc).unwrap()),
        Backend::Sqlite => Arc::new(SqliteDrawerStore::from_path(&path, NOW, hlc, 5.0).unwrap()),
    };
    Open { store, _scratch: scratch }
}

/// A room-level tunnel between two rooms, with no drawer endpoints.
pub(super) fn tunnel(id: &str) -> Tunnel {
    Tunnel::new(
        id.to_string(),
        "Wing".into(),
        "Room".into(),
        "Wing".into(),
        "Room".into(),
        format!("edge-{id}"),
        "filer".into(),
        NOW,
    )
}

/// A tunnel inserted already retired (bit 13 set), so an unretire has a row to clear.
pub(super) fn retired_on_insert(id: &str) -> Tunnel {
    let mut t = tunnel(id);
    t.operational_bitmap = Tunnel::IS_RETIRED_BIT;
    t
}

/// A parent tunnel whose child endpoint is `child`.
pub(super) fn parent_of(id: &str, child: &str) -> Tunnel {
    let mut t = tunnel(id);
    t.kind = TunnelKind::Parent;
    t.source_drawer_id = Some(child.to_string());
    t
}

fn tunnel_key(id: &str) -> StoragePredicate {
    StoragePredicate::Eq(Column::new("tunnels", "id"), TypedValue::Text(id.to_string()))
}

/// Every stored column of the tunnel's row, as text, so an unchanged row compares equal.
pub(super) fn tunnel_row(store: &dyn DrawerStore, id: &str) -> String {
    let rows = store
        .storage()
        .expect("storage must be available")
        .row_store()
        .query("tunnels", Some(&tunnel_key(id)), &[], None, None)
        .expect("tunnel row read");
    format!("{rows:?}")
}

/// The audit events of one tunnel, in HLC order.
pub(super) fn audit_of(store: &dyn DrawerStore, id: &str) -> Vec<AuditEvent> {
    store
        .storage()
        .expect("storage must be available")
        .audit_log()
        .events_for_row(deterministic_row_key(id))
        .expect("audit read")
}

/// The number of events in the whole audit log.
pub(super) fn audit_total(store: &dyn DrawerStore) -> usize {
    store
        .storage()
        .expect("storage must be available")
        .audit_log()
        .count()
        .expect("audit count")
}

/// A tunnel inserted through the audited verb and then retired by the legacy write,
/// which writes no audit event.
pub(super) fn retired_tunnel(store: &dyn DrawerStore, id: &str) {
    store
        .add_tunnel_audited(&tunnel(id), "filer-a", NOW + 1)
        .unwrap_or_else(|e| panic!("{id}: insert refused: {e:?}"));
    store.retire_tunnel(id, "omega", NOW + 2).unwrap();
}

/// Observer whose session records the `now` each finish receives and, when
/// `refuse` is set, fails the finish, so the source transaction rolls back.
struct FinishObserver {
    refuse: bool,
    finish_nows: Arc<Mutex<Vec<i64>>>,
}

struct FinishSession {
    refuse: bool,
    finish_nows: Arc<Mutex<Vec<i64>>>,
}

impl SourceMutationObserver for FinishObserver {
    fn session(&self) -> Arc<dyn SourceMutationSession> {
        Arc::new(FinishSession { refuse: self.refuse, finish_nows: Arc::clone(&self.finish_nows) })
    }
}

impl SourceMutationSession for FinishSession {
    fn observe(
        &self,
        _before: Option<&StorageRow>,
        _after: Option<&StorageRow>,
        _rows: &Arc<dyn RowStore>,
        _now: i64,
    ) -> StorageResult<()> {
        Ok(())
    }

    fn finish(&self, _rows: &Arc<dyn RowStore>, now: i64) -> StorageResult<()> {
        self.finish_nows.lock().unwrap().push(now);
        if self.refuse {
            return refused("injected observer finish refusal");
        }
        Ok(())
    }
}

/// Installs the observer on `store` and returns the list its finish calls fill.
pub(super) fn install_observer(store: &dyn DrawerStore, refuse: bool) -> Arc<Mutex<Vec<i64>>> {
    let finish_nows = Arc::new(Mutex::new(Vec::new()));
    let observer: Arc<dyn SourceMutationObserver> =
        Arc::new(FinishObserver { refuse, finish_nows: Arc::clone(&finish_nows) });
    assert!(store.set_source_mutation_observer(Some(observer)), "the observer installs");
    finish_nows
}

/// What the fault fixture refuses.
#[derive(Clone)]
pub(super) enum Refusal {
    /// Every audit event on `row` with `verb`, through each append route.
    AuditOf { row: RowKey, verb: &'static str },
    /// The insert of the tunnel row `id`, through each insert route.
    RowInsertOf { id: String },
    /// Any update that pins the tunnel row `id` by its id.
    RowUpdateOf { id: String },
}

/// Storage wrapper over native storage. Its audit log and row store refuse the
/// targeted write on every route, and forward everything else unchanged.
struct RefusingStorage {
    inner: Arc<dyn Storage>,
    refusal: Refusal,
}

/// The transaction view a refusing transaction hands its block: the same rows and
/// blobs as the real transaction, with the refusing audit log and row store.
struct RefusingTxn<'a> {
    inner: &'a dyn StorageTransaction,
    refusal: Refusal,
}

impl StorageTransaction for RefusingTxn<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(RefusingRows { inner: self.inner.row_store(), refusal: self.refusal.clone() })
    }

    fn blob_store(&self) -> Arc<dyn BlobStore> {
        self.inner.blob_store()
    }

    fn audit_log(&self) -> Arc<dyn AuditLog> {
        Arc::new(RefusingAudit { inner: self.inner.audit_log(), refusal: self.refusal.clone() })
    }
}

impl Storage for RefusingStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }

    fn has_no_tables(&self) -> StorageResult<bool> {
        self.inner.has_no_tables()
    }

    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(RefusingRows { inner: Storage::row_store(&*self.inner), refusal: self.refusal.clone() })
    }

    fn blob_store(&self) -> Arc<dyn BlobStore> {
        Storage::blob_store(&*self.inner)
    }

    fn audit_log(&self) -> Arc<dyn AuditLog> {
        Arc::new(RefusingAudit { inner: Storage::audit_log(&*self.inner), refusal: self.refusal.clone() })
    }

    fn observer(&self) -> Arc<dyn StorageObserver> {
        self.inner.observer()
    }

    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open(schema)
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

    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open_existing(schema)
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
        self.inner.transaction(isolation, &mut |txn| {
            block(&RefusingTxn { inner: txn, refusal: self.refusal.clone() })
        })
    }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing_for_upgrade(schema) }
    fn database_has_user_tables(&self) -> StorageResult<bool> { self.inner.database_has_user_tables() }
}

/// An open store on one backend whose storage is wrapped by `refusal`. The store is
/// the same core the native constructors build; only the storage handle differs.
pub(super) fn open_refusing(backend: Backend, refusal: Refusal) -> Open {
    let scratch = ScratchDir::new("tunnel-audit-refusing");
    let path = scratch.file("tunnel_audit_refusing.sqlite");
    let base: Arc<dyn Storage> = match backend {
        Backend::InMemory => Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())),
        Backend::Sqlite => Arc::new(
            SqliteStorage::new(EstateConfiguration::new(
                Uuid::new_v4(),
                BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 5.0 },
            ))
            .unwrap(),
        ),
    };
    let storage: Arc<dyn Storage> = Arc::new(RefusingStorage { inner: base, refusal });
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_dyn_storage(storage, NOW, Some(HLCGenerator::new(HLC_NODE))).unwrap(),
    );
    Open { store, _scratch: scratch }
}

const AUDIT_REFUSAL: &str = "injected tunnel audit refusal";

/// An audit log that refuses the targeted event on `append` and `append_batch`.
struct RefusingAudit {
    inner: Arc<dyn AuditLog>,
    refusal: Refusal,
}

impl RefusingAudit {
    fn refuses(&self, event: &AuditEvent) -> bool {
        match &self.refusal {
            Refusal::AuditOf { row, verb } => event.row_id == *row && event.verb == *verb,
            _ => false,
        }
    }
}

impl AuditLog for RefusingAudit {
    fn append(&self, event: AuditEvent) -> StorageResult<()> {
        if self.refuses(&event) {
            return refused(AUDIT_REFUSAL);
        }
        self.inner.append(event)
    }

    /// A batch with one targeted event is refused whole, as a single append is.
    fn append_batch(&self, events: Vec<AuditEvent>) -> StorageResult<()> {
        if events.iter().any(|event| self.refuses(event)) {
            return refused(AUDIT_REFUSAL);
        }
        self.inner.append_batch(events)
    }

    fn iterate(&self, after: Option<HLC>, row_id: Option<RowKey>, limit: usize) -> StorageResult<Vec<AuditEvent>> {
        self.inner.iterate(after, row_id, limit)
    }

    fn events_for_row(&self, row_id: RowKey) -> StorageResult<Vec<AuditEvent>> {
        self.inner.events_for_row(row_id)
    }

    fn row_ids_with_audit_verbs(&self, row_ids: &[RowKey], verbs: &[&str]) -> StorageResult<HashSet<RowKey>> {
        self.inner.row_ids_with_audit_verbs(row_ids, verbs)
    }

    fn count(&self) -> StorageResult<usize> {
        self.inner.count()
    }
}

const ROW_REFUSAL: &str = "injected tunnel row refusal";

/// A row store that refuses the armed tunnel insert/upsert or id-targeted update.
struct RefusingRows {
    inner: Arc<dyn RowStore>,
    refusal: Refusal,
}

impl RefusingRows {
    fn refuses(&self, table: &str, values: &BTreeMap<String, TypedValue>) -> bool {
        match &self.refusal {
            Refusal::RowInsertOf { id } => {
                table == "tunnels" && matches!(values.get("id"), Some(TypedValue::Text(text)) if text == id)
            }
            _ => false,
        }
    }
}

/// Whether `predicate` pins the row whose id text is `id`, directly or in a conjunction.
fn targets_id(predicate: &StoragePredicate, id: &str) -> bool {
    match predicate {
        StoragePredicate::Eq(column, TypedValue::Text(text)) => column.name == "id" && text == id,
        StoragePredicate::And(parts) => parts.iter().any(|part| targets_id(part, id)),
        _ => false,
    }
}

impl RowStore for RefusingRows {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        if self.refuses(table, &values) {
            return refused(ROW_REFUSAL);
        }
        self.inner.insert(table, values)
    }

    fn upsert(&self, table: &str, values: BTreeMap<String, TypedValue>, conflicts: &[String]) -> StorageResult<RowHandle> {
        if self.refuses(table, &values) {
            return refused(ROW_REFUSAL);
        }
        self.inner.upsert(table, values, conflicts)
    }

    fn update(&self, table: &str, values: BTreeMap<String, TypedValue>, predicate: &StoragePredicate) -> StorageResult<usize> {
        if let Refusal::RowUpdateOf { id } = &self.refusal {
            if table == "tunnels" && targets_id(predicate, id) {
                return refused(ROW_REFUSAL);
            }
        }
        self.inner.update(table, values, predicate)
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.delete(table, predicate)
    }

    fn insert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        if self.refuses(table, &values) {
            return refused(ROW_REFUSAL);
        }
        self.inner.insert_sync(table, values)
    }

    fn upsert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>, conflicts: &[String]) -> StorageResult<RowHandle> {
        if self.refuses(table, &values) {
            return refused(ROW_REFUSAL);
        }
        self.inner.upsert_sync(table, values, conflicts)
    }

    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.delete_sync(table, predicate)
    }

    fn query(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        self.inner.query(table, predicate, order, limit, offset)
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.inner.count(table, predicate)
    }

    fn query_projected(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        self.inner.query_projected(table, columns, predicate, order, limit, offset)
    }

    fn query_skip_corrupt(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.inner.query_skip_corrupt(table, predicate, order, limit, offset)
    }

    fn query_projected_skip_corrupt(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.inner.query_projected_skip_corrupt(table, columns, predicate, order, limit, offset)
    }

    fn query_as_of(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>, as_of: Option<AsOfCoordinate>) -> StorageResult<Vec<StorageRow>> {
        self.inner.query_as_of(table, predicate, order, limit, offset, as_of)
    }

    fn query_projected_as_of(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>, as_of: Option<AsOfCoordinate>) -> StorageResult<Vec<StorageRow>> {
        self.inner.query_projected_as_of(table, columns, predicate, order, limit, offset, as_of)
    }

    fn query_skip_corrupt_as_of(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>, as_of: Option<AsOfCoordinate>) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.inner.query_skip_corrupt_as_of(table, predicate, order, limit, offset, as_of)
    }
}
