//! The probe storage and the barrier and gate that hold a thread at a storage operation.
//! Over 150 lines: it is the expunge fence groups' shared probe double (storage, row store and transaction wrappers with their gates), kept whole under 300 so each group file stays tests only.

use super::fixtures::{FENCE, WAIT};
use super::*;

// ----- gates and probes --------------------------------------------------------

/// A row operation as the probe records it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Op {
    Insert,
    Upsert,
    Update,
    Delete,
    InsertSync,
    UpsertSync,
    DeleteSync,
    Query,
    Count,
}

/// Holds the threads that reach it until the test opens it. Every wait is bounded by WAIT.
pub(super) struct Barrier {
    state: Mutex<BarrierState>,
    changed: Condvar,
}

#[derive(Default)]
struct BarrierState {
    arrivals: usize,
    open: bool,
}

impl Barrier {
    pub(super) fn new() -> Arc<Barrier> {
        Arc::new(Barrier { state: Mutex::new(BarrierState::default()), changed: Condvar::new() })
    }

    /// Counts one arrival and returns how many have arrived, this one included.
    pub(super) fn arrive(&self) -> usize {
        let mut state = self.state.lock().expect("barrier lock");
        state.arrivals += 1;
        let arrivals = state.arrivals;
        self.changed.notify_all();
        arrivals
    }

    /// Blocks the calling thread until the barrier opens, or until WAIT passes.
    pub(super) fn hold(&self) {
        let state = self.state.lock().expect("barrier lock");
        let _ = self.changed.wait_timeout_while(state, WAIT, |s| !s.open).expect("barrier wait");
    }

    /// Waits, bounded by WAIT, until at least `n` arrivals are counted. Returns whether they were.
    pub(super) fn wait_for_arrivals(&self, n: usize) -> bool {
        let state = self.state.lock().expect("barrier lock");
        let (state, _) = self.changed.wait_timeout_while(state, WAIT, |s| s.arrivals < n).expect("barrier wait");
        state.arrivals >= n
    }

    pub(super) fn open(&self) {
        self.state.lock().expect("barrier lock").open = true;
        self.changed.notify_all();
    }
}

/// Holds the first matching row operation of a probe at the barrier. `op` None matches any
/// operation on `table`. A match holds only while `when` is true.
pub(super) struct Gate {
    pub(super) table: &'static str,
    pub(super) op: Option<Op>,
    pub(super) when: Box<dyn Fn() -> bool + Send + Sync>,
    pub(super) barrier: Arc<Barrier>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct TransactionContext {
    id: Uuid,
    pub(super) isolation: IsolationLevel,
}

#[derive(Clone, Debug)]
pub(super) struct ObservedOperation {
    pub(super) table: String,
    pub(super) op: Op,
    pub(super) bound: usize,
    pub(super) transaction: Option<TransactionContext>,
}

/// Records operation order, transaction identity and isolation, and binding counts
/// for write values and the predicate forms handled by `bound_values`.
/// A failed transaction signals after rollback when `transaction_failed` is set.
#[derive(Default)]
pub(super) struct Probe {
    pub(super) refuse: Vec<(&'static str, Op)>,
    pub(super) gate: Option<Gate>,
    pub(super) transaction_failed: Option<Arc<Barrier>>,
    pub(super) seen: Mutex<Vec<ObservedOperation>>,
}

impl Probe {
    /// Records one row operation, then holds it at the gate and refuses it when configured.
    fn hit(&self, table: &str, op: Op, bound: usize, transaction: Option<TransactionContext>) -> StorageResult<()> {
        self.seen.lock().expect("probe log").push(ObservedOperation { table: table.to_string(), op, bound, transaction });
        if let Some(gate) = &self.gate {
            if gate.table == table && gate.op.map_or(true, |o| o == op) && (gate.when)() {
                gate.barrier.arrive();
                gate.barrier.hold();
            }
        }
        if self.refuse.iter().any(|(t, o)| *t == table && *o == op) {
            return Err(StorageError::InvalidQuery { detail: format!("table {table} is refused by the probe") });
        }
        Ok(())
    }

    /// Every row operation the probe saw, in order.
    pub(super) fn operations(&self) -> Vec<ObservedOperation> {
        self.seen.lock().expect("probe log").clone()
    }

    /// The largest number of values any row operation bound.
    pub(super) fn max_bound(&self) -> usize {
        self.seen.lock().expect("probe log").iter().map(|operation| operation.bound).max().unwrap_or(0)
    }
}

/// Counts Eq and In bindings recursively under And; other predicate forms contribute zero.
fn bound_values(predicate: &StoragePredicate) -> usize {
    match predicate {
        StoragePredicate::And(parts) => parts.iter().map(bound_values).sum::<usize>(),
        StoragePredicate::Eq(_, _) => 1,
        StoragePredicate::In(_, values) => values.len(),
        _ => 0,
    }
}

struct ProbeRows {
    inner: Arc<dyn RowStore>,
    probe: Arc<Probe>,
    transaction: Option<TransactionContext>,
}

struct ProbeTransaction<'a> {
    inner: &'a dyn StorageTransaction,
    probe: Arc<Probe>,
    context: TransactionContext,
}

struct ProbeStorage {
    inner: Arc<dyn Storage>,
    probe: Arc<Probe>,
}

impl RowStore for ProbeRows {
    fn insert(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.probe.hit(t, Op::Insert, v.len(), self.transaction)?;
        self.inner.insert(t, v)
    }
    fn upsert(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> {
        self.probe.hit(t, Op::Upsert, v.len(), self.transaction)?;
        self.inner.upsert(t, v, c)
    }
    fn update(&self, t: &str, v: BTreeMap<String, TypedValue>, p: &StoragePredicate) -> StorageResult<usize> {
        self.probe.hit(t, Op::Update, v.len() + bound_values(p), self.transaction)?;
        self.inner.update(t, v, p)
    }
    fn delete(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> {
        self.probe.hit(t, Op::Delete, bound_values(p), self.transaction)?;
        self.inner.delete(t, p)
    }
    fn insert_sync(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.probe.hit(t, Op::InsertSync, v.len(), self.transaction)?;
        self.inner.insert_sync(t, v)
    }
    fn upsert_sync(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> {
        self.probe.hit(t, Op::UpsertSync, v.len(), self.transaction)?;
        self.inner.upsert_sync(t, v, c)
    }
    fn delete_sync(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> {
        self.probe.hit(t, Op::DeleteSync, bound_values(p), self.transaction)?;
        self.inner.delete_sync(t, p)
    }
    fn query(&self, t: &str, p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>)
        -> StorageResult<Vec<StorageRow>> {
        self.probe.hit(t, Op::Query, p.map_or(0, bound_values), self.transaction)?;
        self.inner.query(t, p, o, l, f)
    }
    fn count(&self, t: &str, p: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.probe.hit(t, Op::Count, p.map_or(0, bound_values), self.transaction)?;
        self.inner.count(t, p)
    }
}

impl StorageTransaction for ProbeTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(ProbeRows { inner: self.inner.row_store(), probe: self.probe.clone(), transaction: Some(self.context) })
    }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> { self.inner.audit_log() }
}

impl Storage for ProbeStorage {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(ProbeRows { inner: self.inner.row_store(), probe: self.probe.clone(), transaction: None })
    }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn persistence_kit::StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<persistence_kit::SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old, new)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn table_exists(&self, name: &str) -> StorageResult<bool> { self.inner.table_exists(name) }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing(schema) }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing_for_upgrade(schema) }
    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        let context = TransactionContext { id: Uuid::new_v4(), isolation };
        let result = self.inner.transaction(isolation, &mut |txn| {
            block(&ProbeTransaction { inner: txn, probe: self.probe.clone(), context })
        });
        if result.is_err() {
            if let Some(failed) = &self.probe.transaction_failed {
                failed.arrive();
            }
        }
        result
    }
}

/// Wraps `inner` in a probe. Returns the wrapped storage and the probe to inspect.
pub(super) fn probed(inner: &Arc<dyn Storage>, probe: Probe) -> (Arc<dyn Storage>, Arc<Probe>) {
    let probe = Arc::new(probe);
    let storage: Arc<dyn Storage> = Arc::new(ProbeStorage { inner: inner.clone(), probe: probe.clone() });
    (storage, probe)
}

/// Every fence read and outbox operation must use the append's actual transaction
/// handle, not a root row store while a transaction happens to be open elsewhere.
pub(super) fn assert_enqueue_transaction(operations: &[ObservedOperation], stamps_metadata: bool) {
    let append = operations.iter().position(|operation| {
        operation.table == FED_OUTBOX_TABLE && matches!(operation.op, Op::Insert | Op::InsertSync | Op::Upsert | Op::UpsertSync)
    }).expect("the capture actually appended an outbox row");
    let transaction = operations[append].transaction.expect("the append uses a transaction row store");
    assert_eq!(transaction.isolation, IsolationLevel::Serializable, "the append transaction is serializable");
    let first_fence = operations.iter().position(|operation| {
        operation.table == FENCE && matches!(operation.op, Op::Query | Op::Count)
    }).expect("the capture actually read its fence");
    assert!(first_fence < append, "the fence is checked before the append");
    for (index, operation) in operations.iter().enumerate() {
        if operation.table == FENCE || operation.table == FED_OUTBOX_TABLE
            || operation.table == FED_SYNC_META_TABLE || operation.table == FED_SYNC_META_COLS_TABLE
        {
            assert_eq!(operation.transaction, Some(transaction), "all capture operations share the append transaction: {operation:?}");
        }
        if operation.table == FED_SYNC_META_TABLE || operation.table == FED_SYNC_META_COLS_TABLE {
            assert!(first_fence < index, "the fence precedes every metadata operation: {operation:?}");
        }
    }
    if stamps_metadata {
        for table in [FED_SYNC_META_TABLE, FED_SYNC_META_COLS_TABLE] {
            assert!(operations.iter().any(|operation| {
                operation.table == table && matches!(operation.op, Op::Insert | Op::InsertSync | Op::Upsert | Op::UpsertSync | Op::Update)
            }), "the field-LWW control capture stamps {table}, so the ordering assertion is not vacuous");
        }
    }
}
