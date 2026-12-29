// terminal_commit_support.rs: `TerminalCommitStorage`, `TerminalCommitGate` and `TerminalAttemptBackend`, shared fixtures for the terminal-commit seam; over 150 lines because splitting the trait impls would split one fake.
use super::super::*;
use persistence_kit::Storage;
use queuekit::backend::WatchHandler;
use queuekit::{ArtifactRef, QueueError, SessionId, StreamId};
use std::any::Any;

/// Holds the first terminal completion (the `cur -> done` update on
/// `queuekit_jobs`) inside its real SQLite transaction: after the update,
/// before COMMIT. The hold ends when the test drops its release sender.
pub(super) struct TerminalCommitGate {
    pub(super) armed: AtomicBool,
    pub(super) held: Mutex<std::sync::mpsc::Sender<()>>,
    pub(super) release: Mutex<std::sync::mpsc::Receiver<()>>,
}

impl TerminalCommitGate {
    /// Park the committing thread. A dropped sender ends the hold as well,
    /// so a failing assertion releases the transaction while unwinding.
    pub(super) fn hold_until_released(&self) {
        let _ = self.held.lock().expect("held sender").send(());
        let _ = self.release.lock().expect("release receiver").recv();
    }
}

/// Row store that flags a transaction once it writes a terminal job status.
struct TerminalCommitRows {
    inner: Arc<dyn persistence_kit::RowStore>,
    terminal: Arc<AtomicBool>,
}

impl persistence_kit::RowStore for TerminalCommitRows {
    fn insert(&self, table: &str, values: std::collections::BTreeMap<String, persistence_kit::TypedValue>) -> persistence_kit::StorageResult<persistence_kit::RowHandle> {
        self.inner.insert(table, values)
    }
    fn upsert(&self, table: &str, values: std::collections::BTreeMap<String, persistence_kit::TypedValue>, columns: &[String]) -> persistence_kit::StorageResult<persistence_kit::RowHandle> {
        self.inner.upsert(table, values, columns)
    }
    fn update(&self, table: &str, values: std::collections::BTreeMap<String, persistence_kit::TypedValue>, predicate: &persistence_kit::StoragePredicate) -> persistence_kit::StorageResult<usize> {
        if table == "queuekit_jobs"
            && values.get("status") == Some(&persistence_kit::TypedValue::Text("done".into()))
        {
            self.terminal.store(true, Ordering::SeqCst);
        }
        self.inner.update(table, values, predicate)
    }
    fn delete(&self, table: &str, predicate: &persistence_kit::StoragePredicate) -> persistence_kit::StorageResult<usize> {
        self.inner.delete(table, predicate)
    }
    fn query(&self, table: &str, predicate: Option<&persistence_kit::StoragePredicate>, order: &[persistence_kit::OrderClause], limit: Option<usize>, offset: Option<usize>) -> persistence_kit::StorageResult<Vec<persistence_kit::StorageRow>> {
        self.inner.query(table, predicate, order, limit, offset)
    }
    fn count(&self, table: &str, predicate: Option<&persistence_kit::StoragePredicate>) -> persistence_kit::StorageResult<usize> {
        self.inner.count(table, predicate)
    }
}

/// Supplies the terminal-flagging row store inside the backend's transaction.
struct TerminalCommitTransaction<'a> {
    inner: &'a dyn persistence_kit::StorageTransaction,
    terminal: Arc<AtomicBool>,
}

impl persistence_kit::StorageTransaction for TerminalCommitTransaction<'_> {
    fn row_store(&self) -> Arc<dyn persistence_kit::RowStore> {
        Arc::new(TerminalCommitRows { inner: self.inner.row_store(), terminal: Arc::clone(&self.terminal) })
    }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> { self.inner.audit_log() }
}

/// Forwards to a real SQLite storage and holds its first terminal completion.
pub(super) struct TerminalCommitStorage {
    pub(super) inner: Arc<dyn Storage>,
    pub(super) gate: Arc<TerminalCommitGate>,
}

impl Storage for TerminalCommitStorage {
    fn configuration(&self) -> &persistence_kit::EstateConfiguration {
        self.inner.configuration()
    }
    fn row_store(&self) -> Arc<dyn persistence_kit::RowStore> {
        self.inner.row_store()
    }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> {
        self.inner.blob_store()
    }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> {
        self.inner.audit_log()
    }
    fn observer(&self) -> Arc<dyn persistence_kit::StorageObserver> {
        self.inner.observer()
    }
    fn dataset_store(
        &self,
    ) -> persistence_kit::StorageResult<Arc<dyn persistence_kit::dataset_store::DatasetStore>>
    {
        self.inner.dataset_store()
    }
    fn merge_shard(
        &self,
        shard_path: &str,
        copy_sql: &[String],
    ) -> persistence_kit::StorageResult<()> {
        self.inner.merge_shard(shard_path, copy_sql)
    }
    fn encryption_pending(&self) -> bool {
        self.inner.encryption_pending()
    }
    fn open(&self, schema: &persistence_kit::SchemaDeclaration) -> persistence_kit::StorageResult<()> {
        self.inner.open(schema)
    }
    fn close(&self) -> persistence_kit::StorageResult<()> {
        self.inner.close()
    }
    fn current_schema_version(&self) -> persistence_kit::StorageResult<i32> {
        self.inner.current_schema_version()
    }
    fn current_schema_version_for(&self, kit_id: &str) -> persistence_kit::StorageResult<i32> {
        self.inner.current_schema_version_for(kit_id)
    }
    fn rename_schema_kit(
        &self,
        old_kit_id: &str,
        new_kit_id: &str,
    ) -> persistence_kit::StorageResult<persistence_kit::SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old_kit_id, new_kit_id)
    }
    fn migrate(&self, schema: &persistence_kit::SchemaDeclaration) -> persistence_kit::StorageResult<()> {
        self.inner.migrate(schema)
    }
    /// Run the real transaction. The first one that writes a terminal status
    /// is held after its block and before the backend commits it.
    fn transaction(
        &self,
        isolation: persistence_kit::IsolationLevel,
        block: &mut dyn FnMut(&dyn persistence_kit::StorageTransaction) -> persistence_kit::StorageResult<()>,
    ) -> persistence_kit::StorageResult<()> {
        self.inner.transaction(isolation, &mut |transaction| {
            let terminal = Arc::new(AtomicBool::new(false));
            block(&TerminalCommitTransaction { inner: transaction, terminal: Arc::clone(&terminal) })?;
            if terminal.load(Ordering::SeqCst) && self.gate.armed.swap(false, Ordering::SeqCst) {
                self.gate.hold_until_released();
            }
            Ok(())
        })
    }
    fn with_bulk_writes(
        &self,
        block: &mut dyn FnMut() -> persistence_kit::StorageResult<()>,
    ) -> persistence_kit::StorageResult<()> {
        self.inner.with_bulk_writes(block)
    }
    fn with_deferred_checkpoints(
        &self,
        wal_pages: i64,
        block: &mut dyn FnMut() -> persistence_kit::StorageResult<()>,
    ) -> persistence_kit::StorageResult<()> {
        self.inner.with_deferred_checkpoints(wal_pages, block)
    }
}

/// Scripted queue backend for `terminal_commits_rearm_drain_window`. Each barrier
/// attempt commits one real terminal completion and then reports the deadline
/// timeout an attempt returns when its reply predates that commit. Arming the
/// shared gate before the last commit holds that transaction after its update.
pub(super) struct TerminalAttemptBackend {
    pub(super) inner: PersistenceKitBackend,
    pub(super) pending_terminals: Arc<Mutex<std::collections::VecDeque<JobId>>>,
    pub(super) terminal_commits: Arc<std::sync::atomic::AtomicUsize>,
    pub(super) fail_replies: Arc<AtomicBool>,
    pub(super) final_gate: Arc<TerminalCommitGate>,
}

impl QueueBackend for TerminalAttemptBackend {
    fn write(&self, job: &Job) -> Result<(), QueueError> {
        self.inner.write(job)
    }

    fn drain_available(&self, limit: usize) -> Result<Vec<(Job, SessionId)>, QueueError> {
        self.inner.drain_available(limit)
    }

    fn complete(
        &self,
        job_id: &JobId,
        status: ObservationStatus,
        artifacts: Vec<ArtifactRef>,
    ) -> Result<(), QueueError> {
        if self.fail_replies.load(Ordering::SeqCst) {
            return Err(QueueError::BackendUnavailable("injected reply failure".to_string()));
        }
        self.inner.complete(job_id, status, artifacts)
    }

    fn in_flight(&self) -> Result<Vec<Job>, QueueError> {
        self.inner.in_flight()
    }

    fn in_flight_count(&self) -> Result<usize, QueueError> {
        self.inner.in_flight_count()
    }

    fn in_flight_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        self.inner.in_flight_count_for_stream(stream)
    }

    fn completed(&self, stream: Option<&StreamId>) -> Result<Vec<Job>, QueueError> {
        self.inner.completed(stream)
    }

    fn pending_count(&self) -> Result<usize, QueueError> {
        self.inner.pending_count()
    }

    fn pending_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        self.inner.pending_count_for_stream(stream)
    }

    fn drain_available_for_stream(
        &self,
        stream: &StreamId,
        limit: usize,
    ) -> Result<Vec<(Job, SessionId)>, QueueError> {
        self.inner.drain_available_for_stream(stream, limit)
    }

    fn outstanding_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        self.inner.outstanding_count_for_stream(stream)
    }

    fn await_drain_for_stream(
        &self,
        stream: &StreamId,
        _poll_interval: Duration,
        _timeout: Duration,
    ) -> Result<(), QueueError> {
        if self.inner.outstanding_count_for_stream(stream)? == 0 {
            return Ok(());
        }
        let (next, last) = {
            let mut pending = self.pending_terminals.lock().expect("terminal script");
            let next = pending.pop_front();
            (next, pending.is_empty())
        };
        if let Some(job_id) = next {
            if last {
                self.final_gate.armed.store(true, Ordering::SeqCst);
            }
            self.inner.complete(&job_id, ObservationStatus::Done, Vec::new())?;
            self.terminal_commits.fetch_add(1, Ordering::SeqCst);
        }
        Err(QueueError::DrainTimeout {
            pending: self.inner.pending_count_for_stream(stream)?,
            in_flight: self.inner.in_flight_count_for_stream(stream)?,
        })
    }

    fn watch(&self, handler: WatchHandler) -> Result<(), QueueError> {
        self.inner.watch(handler)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
