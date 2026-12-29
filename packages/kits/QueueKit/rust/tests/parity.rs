// codechi:test rit
// Tests for the ToolName type, the QueueKit schema and the PersistenceKit
// backend. Covers:
//   - ToolName + allowlist validation
//   - QueueKitSchema shape (kitID, version, table name, column set)
//   - PersistenceKitBackend round-trip (send/drain/complete/in_flight/completed)
//   - pending_count() across enqueue/drain/complete states
//   - watch() fires on enqueue and delivers via drain_available(limit)
//   - QueueError::UnknownTool and QueueError::StaleTmpFile variants
//
// Requires --features persistencekit.

use std::sync::Arc;
use std::time::Duration;
use uuid::Uuid;

use queuekit::{
    ArtifactRef, HLC, Job, JobId, ObservationStatus, QueueBackend, QueueError,
    StreamId, ToolName, QUEUE_KIT_TABLE_NAME,
};
use queuekit::persistencekit::{PersistenceKitBackend, QueueKitSchema};
use serde_json::Map;

use persistence_kit::{BackendConfiguration, EstateConfiguration};
use persistence_kit::inmemory::InMemoryStorage;

use crate::kit_job_support::make_backend;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Build an in-memory Storage instance and open the QueueKit schema on it.
fn make_storage() -> Arc<InMemoryStorage> {
    let cfg = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    let storage = Arc::new(InMemoryStorage::new(cfg));
    PersistenceKitBackend::open_schema(storage.as_ref())
        .expect("open_schema failed");
    storage
}

fn test_job(i: u64) -> Job {
    Job {
        id: JobId(format!("job-{:04}", i)),
        stream_id: StreamId("test-stream".to_string()),
        submitted_at: HLC {
            physical_time: 1_700_000_000_000 + i as i64,
            logical_count: 0,
            node_id: 1,
        },
        priority: 50,
        payload: b"payload".to_vec(),
        extensions: Map::new(),
    }
}

// ---------------------------------------------------------------------------
// ToolName tests
// ---------------------------------------------------------------------------

#[test]
fn tool_name_round_trip() {
    let t = ToolName::new("bilby");
    assert_eq!(t.raw_value(), "bilby");
    assert_eq!(t.0, "bilby");
}

#[test]
fn tool_name_validate_found() {
    let allowlist = vec![
        ToolName::new("bilby"),
        ToolName::new("nagatha"),
        ToolName::new("adams"),
    ];
    let t = ToolName::new("nagatha");
    assert!(t.validate(&allowlist).is_ok());
}

#[test]
fn tool_name_validate_not_found_returns_unknown_tool() {
    let allowlist = vec![ToolName::new("bilby"), ToolName::new("adams")];
    let t = ToolName::new("imposter");
    let err = t.validate(&allowlist).unwrap_err();
    match err {
        QueueError::UnknownTool(name) => assert_eq!(name, "imposter"),
        other => panic!("expected UnknownTool, got {:?}", other),
    }
}

#[test]
fn tool_name_validate_empty_allowlist_returns_unknown_tool() {
    let t = ToolName::new("bilby");
    let err = t.validate(&[]).unwrap_err();
    assert!(matches!(err, QueueError::UnknownTool(_)));
}

// ---------------------------------------------------------------------------
// QueueError::StaleTmpFile
// ---------------------------------------------------------------------------

#[test]
fn stale_tmp_file_error_carries_path_and_age() {
    let err = QueueError::StaleTmpFile {
        path: "/tmp/stale".to_string(),
        age_secs: 301.5,
    };
    // Pattern-match to confirm the variant exists and fields are accessible.
    match err {
        QueueError::StaleTmpFile { path, age_secs } => {
            assert_eq!(path, "/tmp/stale");
            assert!((age_secs - 301.5).abs() < 0.001);
        }
        other => panic!("unexpected variant {:?}", other),
    }
}

// ---------------------------------------------------------------------------
// QueueKitSchema tests
// ---------------------------------------------------------------------------

#[test]
fn schema_kit_id_and_version() {
    assert_eq!(QueueKitSchema::KIT_ID, "QueueKit");
    assert_eq!(QueueKitSchema::VERSION, 1);
}

#[test]
fn schema_table_name_constant() {
    // QUEUE_KIT_TABLE_NAME constant matches the expected literal.
    assert_eq!(QUEUE_KIT_TABLE_NAME, "queuekit_jobs");
}

#[test]
fn schema_declaration_has_expected_table() {
    let decl = QueueKitSchema::declaration();
    assert_eq!(decl.kit_id, "QueueKit");
    assert_eq!(decl.version, 1);
    assert_eq!(decl.tables.len(), 1);
    let table = &decl.tables[0];
    assert_eq!(table.name, "queuekit_jobs");
    // Must not be append-only: rows are updated in place.
    assert!(!table.append_only, "queuekit_jobs must not be append-only");
    // Primary key is ["id"].
    assert_eq!(table.primary_key, vec!["id".to_string()]);
}

#[test]
fn schema_declaration_has_required_columns() {
    let decl = QueueKitSchema::declaration();
    let table = &decl.tables[0];
    let col_names: Vec<&str> = table.columns.iter().map(|c| c.name.as_str()).collect();
    // The full column set must be present.
    for required in &[
        "id", "stream_id", "physical_time", "logical_count", "node_id",
        "priority", "status", "payload", "extensions",
        "signal_status", "artifacts", "session_id",
    ] {
        assert!(
            col_names.contains(required),
            "column '{}' missing from schema; found: {:?}",
            required, col_names
        );
    }
}

#[test]
fn schema_declaration_has_three_indices() {
    let decl = QueueKitSchema::declaration();
    let idx_names: Vec<&str> = decl.indices.iter().map(|i| i.name.as_str()).collect();
    assert!(idx_names.contains(&"idx_queuekit_status"),
        "missing idx_queuekit_status");
    assert!(idx_names.contains(&"idx_queuekit_claim_order"),
        "missing idx_queuekit_claim_order");
    assert!(idx_names.contains(&"idx_queuekit_stream"),
        "missing idx_queuekit_stream");
}

// ---------------------------------------------------------------------------
// PersistenceKitBackend round-trip tests
// ---------------------------------------------------------------------------

#[test]
fn write_and_drain() {
    let backend = make_backend();

    let job = test_job(1);
    backend.write(&job).expect("write");

    let drained = backend.drain_available(100_000).expect("drain");
    assert_eq!(drained.len(), 1);
    let (drained_job, _session) = &drained[0];
    assert_eq!(drained_job.id.0, "job-0001");
    assert_eq!(drained_job.stream_id.0, "test-stream");
    assert_eq!(drained_job.priority, 50);
    assert_eq!(drained_job.payload, b"payload".to_vec());
}

#[test]
fn drain_is_empty_after_claiming() {
    let backend = make_backend();

    backend.write(&test_job(1)).expect("write");
    let first = backend.drain_available(100_000).expect("first drain");
    assert_eq!(first.len(), 1);

    // Second drain sees nothing — already claimed.
    let second = backend.drain_available(100_000).expect("second drain");
    assert!(second.is_empty(), "expected empty drain after claim");
}

#[test]
fn drain_hlc_order() {
    let backend = make_backend();

    // Write jobs with descending physical time to confirm drain returns
    // them in ascending HLC order.
    for i in [3u64, 1, 2] {
        backend.write(&test_job(i)).expect("write");
    }

    let drained = backend.drain_available(100_000).expect("drain");
    assert_eq!(drained.len(), 3);
    let ids: Vec<&str> = drained.iter().map(|(j, _)| j.id.0.as_str()).collect();
    assert_eq!(ids, vec!["job-0001", "job-0002", "job-0003"],
        "drain must return jobs in HLC ascending order");
}

#[test]
fn complete_moves_to_done() {
    let backend = make_backend();

    let job = test_job(1);
    backend.write(&job).expect("write");

    let drained = backend.drain_available(100_000).expect("drain");
    let (drained_job, _) = &drained[0];

    backend.complete(
        &drained_job.id,
        ObservationStatus::Done,
        vec![ArtifactRef::CommitHash("abc123".to_string())],
    ).expect("complete");

    // in_flight should now be empty.
    let in_flight = backend.in_flight().expect("in_flight");
    assert!(in_flight.is_empty(), "in_flight should be empty after complete");

    // completed() should return the job.
    let completed = backend.completed(None).expect("completed");
    assert_eq!(completed.len(), 1);
    assert_eq!(completed[0].id.0, "job-0001");
}

#[test]
fn complete_rejects_non_terminal_status() {
    let backend = make_backend();

    let job = test_job(1);
    backend.write(&job).expect("write");
    let drained = backend.drain_available(100_000).expect("drain");
    let (drained_job, _) = &drained[0];

    let result = backend.complete(
        &drained_job.id,
        ObservationStatus::Running,
        vec![],
    );
    assert!(
        matches!(result, Err(QueueError::InvalidTerminalStatus(_))),
        "expected InvalidTerminalStatus, got {:?}", result
    );
}

#[test]
fn complete_job_not_found() {
    let backend = make_backend();

    let missing_id = JobId("does-not-exist".to_string());
    let result = backend.complete(&missing_id, ObservationStatus::Done, vec![]);
    assert!(
        matches!(result, Err(QueueError::JobNotFound(_))),
        "expected JobNotFound, got {:?}", result
    );
}

// ---------------------------------------------------------------------------
// Single-pass claim + batch complete-by-session.
// ---------------------------------------------------------------------------

// Single-pass claim: every job claimed in one drain shares ONE batch session
// (the bulk new→cur update tags them all), so the batch can be completed in one
// session-scoped update.
#[test]
fn drain_single_pass_shares_one_session() {
    let backend = make_backend();
    for i in 0..5u64 {
        backend.write(&test_job(i)).expect("write");
    }
    let drained = backend.drain_available(100_000).expect("drain");
    assert_eq!(drained.len(), 5);
    let s0 = &drained[0].1;
    assert!(
        drained.iter().all(|(_, s)| s == s0),
        "single-pass claim must tag the whole batch with one session"
    );
    assert!(!s0.0.is_empty(), "session id must be set on claim");
}

// complete_session retires every still-"cur" job of a batch's session in one
// pass: in_flight clears and all land in completed().
#[test]
fn complete_session_retires_whole_batch() {
    let backend = make_backend();
    for i in 0..4u64 {
        backend.write(&test_job(i)).expect("write");
    }
    let drained = backend.drain_available(100_000).expect("drain");
    let session = drained[0].1.clone();
    assert_eq!(backend.in_flight().expect("in_flight").len(), 4);

    let n = backend
        .complete_session(&session, ObservationStatus::Done)
        .expect("complete_session");
    assert_eq!(n, 4, "complete_session must retire all 4 claimed jobs");
    assert!(backend.in_flight().expect("in_flight").is_empty());
    assert_eq!(backend.completed(None).expect("completed").len(), 4);
}

// complete_session is session-scoped: completing one batch's session leaves a
// second batch (claimed under a different session) still in flight.
#[test]
fn complete_session_leaves_other_sessions() {
    let backend = make_backend();
    backend.write(&test_job(1)).expect("write");
    let first = backend.drain_available(100_000).expect("first drain");
    let session_a = first[0].1.clone();

    // A second job enqueued and drained AFTER the first claim gets its own session.
    backend.write(&test_job(2)).expect("write");
    let second = backend.drain_available(100_000).expect("second drain");
    let session_b = second[0].1.clone();
    assert_ne!(session_a, session_b, "distinct drains → distinct sessions");

    // Completing session A must not touch session B's in-flight job.
    let n = backend
        .complete_session(&session_a, ObservationStatus::Done)
        .expect("complete_session");
    assert_eq!(n, 1);
    let in_flight = backend.in_flight().expect("in_flight");
    assert_eq!(in_flight.len(), 1, "session B job must remain in flight");
    assert_eq!(in_flight[0].id.0, "job-0002");
}

// Concurrent drainers never double-claim a job. Two threads drain the same
// PersistenceKit-backed queue at once (the production shape: background worker +
// await pump). The single-pass bulk update atomically flips new→cur, so a given
// row is claimed by exactly one session; reading back by the call's own session
// means the two drainers partition the frontier with zero overlap.
#[test]
fn concurrent_drainers_no_double_claim() {
    use std::sync::Arc;
    let backend = Arc::new(make_backend());
    for i in 0..200u64 {
        backend.write(&test_job(i)).expect("write");
    }
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let b = Arc::clone(&backend);
            std::thread::spawn(move || b.drain_available(100_000).expect("drain"))
        })
        .collect();
    let claimed: Vec<_> =
        handles.into_iter().flat_map(|h| h.join().unwrap()).collect();

    // Every job claimed exactly once — no double-claim.
    let mut ids: Vec<String> = claimed.iter().map(|(j, _)| j.id.0.clone()).collect();
    assert_eq!(ids.len(), 200, "every job must be claimed exactly once");
    ids.sort();
    let before = ids.len();
    ids.dedup();
    assert_eq!(ids.len(), before, "duplicate claim detected across drainers");

    // Each job carries exactly one session; a thread that claimed jobs gave them
    // all the same session (a claim group).
    use std::collections::HashMap;
    let mut by_session: HashMap<String, usize> = HashMap::new();
    for (_, s) in &claimed {
        *by_session.entry(s.0.clone()).or_default() += 1;
    }
    assert_eq!(
        by_session.values().sum::<usize>(),
        200,
        "claimed jobs partition cleanly across sessions"
    );
}

// ---------------------------------------------------------------------------
// Rendezvous storage: forces the claim race deterministically.
//
// `concurrent_drainers_no_double_claim` above depends on the OS scheduler
// putting two drainers' reads inside each other's claim window; on a quiet
// machine one thread can finish its whole claim before the next starts, and a
// claim that returns its read rows instead of the rows it won passes by luck.
// This decorator removes the luck: the first `ARRIVALS` claim reads of the queue
// table block on a shared barrier AFTER reading, so every drainer has read the
// full `new` frontier before any of them flips it. Every later query passes
// straight through. A transaction runs its block over the storage's own handles
// (see `GatedStorage::transaction`); everything else forwards to the wrapped
// InMemoryStorage.
// ---------------------------------------------------------------------------

mod rendezvous {
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Barrier};

    use persistence_kit::audit_log::AuditLog;
    use persistence_kit::blob_store::BlobStore;
    use persistence_kit::error::StorageResult;
    use persistence_kit::observer::StorageObserver;
    use persistence_kit::predicate::{OrderClause, StoragePredicate};
    use persistence_kit::row_store::RowStore;
    use persistence_kit::schema::SchemaDeclaration;
    use persistence_kit::storage::{
        EstateConfiguration, IsolationLevel, SchemaKitRenameOutcome, Storage, StorageTransaction,
    };
    use persistence_kit::types::{RowHandle, StorageRow, TypedValue};
    use queuekit::QUEUE_KIT_TABLE_NAME;

    /// Shared gate: the first `arrivals` queue-table reads wait for each other.
    pub struct Gate {
        barrier: Barrier,
        arrivals: usize,
        seen: AtomicUsize,
    }

    impl Gate {
        pub fn new(arrivals: usize) -> Arc<Self> {
            Arc::new(Gate { barrier: Barrier::new(arrivals), arrivals, seen: AtomicUsize::new(0) })
        }
        fn pass(&self, table: &str) {
            if table == QUEUE_KIT_TABLE_NAME
                && self.seen.fetch_add(1, Ordering::SeqCst) < self.arrivals
            {
                self.barrier.wait();
            }
        }
    }

    struct GatedRowStore {
        inner: Arc<dyn RowStore>,
        gate: Arc<Gate>,
    }

    impl RowStore for GatedRowStore {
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
            // Read first, then wait: the drainer holds its snapshot of the
            // frontier while the others take theirs.
            let rows = self.inner.query(table, predicate, order_by, limit, offset)?;
            self.gate.pass(table);
            Ok(rows)
        }
        fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
            self.inner.count(table, predicate)
        }
    }

    /// The handles a gated "transaction" hands its block: the storage's own,
    /// with the gated row store. See `GatedStorage::transaction`.
    struct InterleavedTxn {
        storage: Arc<dyn Storage>,
        gate: Arc<Gate>,
    }

    impl StorageTransaction for InterleavedTxn {
        fn row_store(&self) -> Arc<dyn RowStore> {
            Arc::new(GatedRowStore { inner: self.storage.row_store(), gate: Arc::clone(&self.gate) })
        }
        fn blob_store(&self) -> Arc<dyn BlobStore> {
            self.storage.blob_store()
        }
        fn audit_log(&self) -> Arc<dyn AuditLog> {
            self.storage.audit_log()
        }
    }

    /// Forwarding storage whose transactions hand the block a gated row store.
    pub struct GatedStorage {
        pub inner: Arc<dyn Storage>,
        pub gate: Arc<Gate>,
    }

    impl Storage for GatedStorage {
        fn configuration(&self) -> &EstateConfiguration {
            self.inner.configuration()
        }
        fn row_store(&self) -> Arc<dyn RowStore> {
            self.inner.row_store()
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
        fn close(&self) -> StorageResult<()> {
            self.inner.close()
        }
        fn current_schema_version(&self) -> StorageResult<i32> {
            self.inner.current_schema_version()
        }
        fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> {
            self.inner.current_schema_version_for(kit_id)
        }
        fn rename_schema_kit(
            &self,
            old_kit_id: &str,
            new_kit_id: &str,
        ) -> StorageResult<SchemaKitRenameOutcome> {
            self.inner.rename_schema_kit(old_kit_id, new_kit_id)
        }
        fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
            self.inner.migrate(schema)
        }
        /// Runs the block over the storage's own handles, not in an InMemory
        /// transaction. InMemory serializes transactions across threads (a
        /// second thread's block waits for the open one, PERSISTENCEKIT_SPEC
        /// B-2a), so the drainers' claim reads could never overlap inside real
        /// blocks and the barrier would wait forever for drainers queued behind
        /// the first. Interleaved blocks are the case the claim must survive on
        /// a backend that does not serialize whole transactions: the guarded
        /// flip gives each row to one session and the read-back by session
        /// returns only what it won.
        fn transaction(
            &self,
            _isolation: IsolationLevel,
            block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
        ) -> StorageResult<()> {
            block(&InterleavedTxn { storage: Arc::clone(&self.inner), gate: Arc::clone(&self.gate) })
        }
    }
}

// Deterministic twin of `concurrent_drainers_no_double_claim`: N drainers are
// forced to read the same 200-row frontier before any flips it (see the
// rendezvous module). The guarded flip gives each row to one session; the claim
// must return only what its session won. A claim that returns its read rows
// hands every drainer all 200 jobs (N x 200 claims), on every run.
#[test]
fn forced_overlapping_drainers_partition_the_frontier() {
    use rendezvous::{Gate, GatedStorage};
    use std::collections::HashSet;
    const DRAINERS: usize = 4;
    let gate = Gate::new(DRAINERS);
    let storage: Arc<dyn persistence_kit::storage::Storage> =
        Arc::new(GatedStorage { inner: make_storage(), gate });
    let backend = Arc::new(PersistenceKitBackend::new(storage));
    for i in 0..200u64 {
        backend.write(&test_job(i)).expect("write");
    }
    let handles: Vec<_> = (0..DRAINERS)
        .map(|_| {
            let b = Arc::clone(&backend);
            std::thread::spawn(move || b.drain_available(100_000).expect("drain"))
        })
        .collect();
    let batches: Vec<Vec<(Job, queuekit::SessionId)>> =
        handles.into_iter().map(|h| h.join().unwrap()).collect();

    let total: usize = batches.iter().map(Vec::len).sum();
    assert_eq!(total, 200, "every job claimed exactly once across {DRAINERS} overlapping drainers");
    let ids: HashSet<String> =
        batches.iter().flatten().map(|(j, _)| j.id.0.clone()).collect();
    assert_eq!(ids.len(), 200, "no job claimed twice, none missed");
    for batch in &batches {
        // One session per drainer, and every returned job is in flight under it.
        let sessions: HashSet<&str> = batch.iter().map(|(_, s)| s.0.as_str()).collect();
        assert!(sessions.len() <= 1, "a drainer's batch shares one session");
        // HLC order holds after the unordered read-back (SPEC I-4).
        assert!(batch.windows(2).all(|w| w[0].0.submitted_at.physical_time
            < w[1].0.submitted_at.physical_time));
    }
    assert_eq!(backend.in_flight().expect("in_flight").len(), 200);
    assert_eq!(backend.pending_count().expect("pending_count"), 0);
}

// At volume, one drain pass claims the WHOLE frontier in a single batch session
// (the O(N) single-pass property) and complete_session retires it in one update.
// slow: 901 jobs is the floor: IN_LIST_CHUNK_SIZE of 900 (packages/kits/PersistenceKit/rust/src/in_list.rs:25) plus one, crossing the claim chunk.
// Its cost is PersistenceKit InMemory (whole-state clone per transaction, inmemory.rs:813; linear IN-list checks per candidate row, inmemory.rs:2045), reported to that lane (QueueKit NOTE #9667).
#[test]
fn single_pass_claim_and_complete_at_volume() {
    let backend = make_backend();
    backend.write_batch(&(0..901u64).map(test_job).collect::<Vec<_>>()).expect("write");
    let drained = backend.drain_available(100_000).expect("drain");
    assert_eq!(drained.len(), 901, "one pass claims the whole frontier");
    let session = drained[0].1.clone();
    assert!(drained.iter().all(|(_, s)| *s == session),
        "the whole batch shares one session");
    let n = backend
        .complete_session(&session, ObservationStatus::Done)
        .expect("complete_session");
    assert_eq!(n, 901, "one update retires the whole batch");
    assert!(backend.in_flight().expect("in_flight").is_empty());
}

// complete_session rejects a non-terminal status (parity with complete()).
#[test]
fn complete_session_rejects_non_terminal_status() {
    let backend = make_backend();
    backend.write(&test_job(1)).expect("write");
    let drained = backend.drain_available(100_000).expect("drain");
    let session = drained[0].1.clone();
    let result = backend.complete_session(&session, ObservationStatus::Running);
    assert!(
        matches!(result, Err(QueueError::InvalidTerminalStatus(_))),
        "expected InvalidTerminalStatus, got {:?}", result
    );
}

#[test]
fn in_flight_returns_cur_jobs() {
    let backend = make_backend();

    backend.write(&test_job(1)).expect("write");
    backend.write(&test_job(2)).expect("write");

    // Before drain: in_flight is empty.
    assert!(backend.in_flight().expect("in_flight").is_empty());

    backend.drain_available(100_000).expect("drain");

    // After drain: both jobs are in_flight.
    let in_flight = backend.in_flight().expect("in_flight");
    assert_eq!(in_flight.len(), 2);
}

#[test]
fn completed_filter_by_stream_id() {
    let backend = make_backend();

    // Write two jobs on different streams.
    let mut j1 = test_job(1);
    j1.stream_id = StreamId("stream-A".to_string());
    let mut j2 = test_job(2);
    j2.stream_id = StreamId("stream-B".to_string());

    backend.write(&j1).expect("write j1");
    backend.write(&j2).expect("write j2");

    let drained = backend.drain_available(100_000).expect("drain");
    for (job, _) in &drained {
        backend.complete(&job.id, ObservationStatus::Done, vec![]).expect("complete");
    }

    // Filter by stream-A should return only j1.
    let a_results = backend.completed(Some(&StreamId("stream-A".to_string())))
        .expect("completed stream-A");
    assert_eq!(a_results.len(), 1);
    assert_eq!(a_results[0].stream_id.0, "stream-A");

    // Filter by stream-B should return only j2.
    let b_results = backend.completed(Some(&StreamId("stream-B".to_string())))
        .expect("completed stream-B");
    assert_eq!(b_results.len(), 1);
    assert_eq!(b_results[0].stream_id.0, "stream-B");

    // No filter returns both.
    let all = backend.completed(None).expect("completed all");
    assert_eq!(all.len(), 2);
}

#[test]
fn extensions_round_trip() {
    let backend = make_backend();

    let mut job = test_job(1);
    let mut ext = Map::new();
    ext.insert("tool".to_string(), serde_json::Value::String("bilby".to_string()));
    ext.insert("priority_label".to_string(), serde_json::Value::String("high".to_string()));
    job.extensions = ext;

    backend.write(&job).expect("write");

    let drained = backend.drain_available(100_000).expect("drain");
    let (drained_job, _) = &drained[0];

    assert_eq!(
        drained_job.extensions.get("tool").and_then(|v| v.as_str()),
        Some("bilby")
    );
    assert_eq!(
        drained_job.extensions.get("priority_label").and_then(|v| v.as_str()),
        Some("high")
    );
}

// ---------------------------------------------------------------------------
// pending_count() — PersistenceKitBackend
//
// COUNT(*) WHERE status = 'new', no claim. Used by the facade's telemetry to
// snapshot queue depth. These tests mirror the
// FilesystemBackend coverage in await_drain.rs::pending_count_tracks_new_frontier.
// ---------------------------------------------------------------------------

// Zero on an empty backend.
#[test]
fn pk_pending_count_empty() {
    let backend = make_backend();
    // No jobs written; pending_count must return 0 (not an error).
    assert_eq!(
        backend.pending_count().expect("pending_count on empty backend"),
        0,
        "empty backend must report zero pending"
    );
}

// Reflects the number of jobs written (status = 'new') before any claim.
#[test]
fn pk_pending_count_after_enqueue() {
    let backend = make_backend();
    backend.write(&test_job(1)).expect("write 1");
    assert_eq!(backend.pending_count().expect("after first write"), 1);
    backend.write(&test_job(2)).expect("write 2");
    assert_eq!(backend.pending_count().expect("after second write"), 2);
    backend.write(&test_job(3)).expect("write 3");
    assert_eq!(backend.pending_count().expect("after third write"), 3);
}

// Drops to zero after drain_available(limit) claims all pending jobs.
#[test]
fn pk_pending_count_drops_after_drain() {
    let backend = make_backend();
    backend.write(&test_job(1)).expect("write 1");
    backend.write(&test_job(2)).expect("write 2");

    // Before drain: two jobs pending, none in-flight.
    assert_eq!(backend.pending_count().expect("before drain"), 2);
    assert!(backend.in_flight().expect("in_flight before drain").is_empty());

    let batch = backend.drain_available(100_000).expect("drain");
    assert_eq!(batch.len(), 2);

    // After drain: pending drops to zero; both jobs are in-flight (status = 'cur').
    assert_eq!(
        backend.pending_count().expect("after drain"),
        0,
        "pending_count must be 0 after drain claims all jobs"
    );
    assert_eq!(backend.in_flight().expect("in_flight after drain").len(), 2);
}

// Stays at zero after all jobs are completed (status = 'done').
#[test]
fn pk_pending_count_zero_after_complete() {
    let backend = make_backend();
    backend.write(&test_job(1)).expect("write");
    let batch = backend.drain_available(100_000).expect("drain");
    for (job, _) in &batch {
        backend.complete(&job.id, ObservationStatus::Done, vec![]).expect("complete");
    }
    // All jobs are now in 'done'; pending_count must still be 0.
    assert_eq!(backend.pending_count().expect("after complete"), 0);
    assert!(backend.in_flight().expect("in_flight after complete").is_empty());
}

// Mixed state: some jobs pending, some in-flight, some completed.
// pending_count counts only the 'new' rows — not 'cur' or 'done'.
#[test]
fn pk_pending_count_mixed_states() {
    let backend = make_backend();
    // Write three jobs.
    backend.write(&test_job(1)).expect("write 1");
    backend.write(&test_job(2)).expect("write 2");
    backend.write(&test_job(3)).expect("write 3");
    assert_eq!(backend.pending_count().expect("all pending"), 3);

    // Drain (claims all three → 'cur').
    let batch = backend.drain_available(100_000).expect("drain");
    assert_eq!(backend.pending_count().expect("all in-flight"), 0);

    // Complete the first job. pending_count still 0; others remain 'cur'.
    backend.complete(&batch[0].0.id, ObservationStatus::Done, vec![])
        .expect("complete job 0");
    assert_eq!(backend.pending_count().expect("two in-flight one done"), 0);

    // Write a fourth job. pending_count is now 1 (only the new one).
    backend.write(&test_job(4)).expect("write 4");
    assert_eq!(
        backend.pending_count().expect("one new two cur one done"),
        1,
        "pending_count must count only 'new' rows"
    );
}

// ---------------------------------------------------------------------------
// watch() — PersistenceKitBackend
//
// Subscribes to INSERT events on the jobs table; each wake re-reads through
// drain_available(limit) so only durably committed rows are delivered. The
// handler receives (Job, SessionID) pairs as they become available.
//
// Test strategy: spawn watch() on a background thread with a handler that
// collects jobs into a shared vec and returns an error after seeing the
// expected count (breaking the watch loop). The main thread writes jobs and
// waits for the collector to signal completion. Bounded wait, no sleep loops.
// ---------------------------------------------------------------------------

// watch() delivers a single job written before the watch call (pre-existing
// job draining on attach). SPEC B-3: watch re-reads
// through drain_available(limit), so jobs already present at subscription time are
// not lost.
#[test]
fn pk_watch_delivers_jobs_on_enqueue() {
    use std::sync::mpsc;

    let storage = make_storage();
    // Coerce Arc<InMemoryStorage> to Arc<dyn Storage> so PersistenceKitBackend::new
    // receives the expected trait-object pointer.
    let storage_dyn: Arc<dyn persistence_kit::storage::Storage> = storage;
    let backend = Arc::new(PersistenceKitBackend::new(Arc::clone(&storage_dyn)));

    // Write one job before starting the watcher, to exercise the
    // "drain anything already present before blocking" path.
    backend.write(&test_job(1)).expect("write before watch");

    let (tx, rx) = mpsc::sync_channel::<queuekit::Job>(4);
    let b = Arc::clone(&backend);

    let watcher_thread = std::thread::spawn(move || {
        b.watch(Box::new(move |job, _session| {
            let _ = tx.send(job.clone());
            // Signal handler break: return error after first delivery so
            // the watch loop exits cleanly. The watch() contract (SPEC B-3)
            // says the loop exits when handler returns an error.
            Err(queuekit::QueueError::WatcherFailed("test stop".to_string()))
        }))
    });

    // Wait up to 5 seconds for the job to arrive via watch.
    let delivered = rx.recv_timeout(Duration::from_secs(5))
        .expect("watch did not deliver the pre-existing job within 5 s");

    assert_eq!(delivered.id.0, "job-0001");

    // The watcher thread should have exited because the handler returned Err.
    watcher_thread.join()
        .expect("watcher thread panicked")
        .ok(); // WatcherFailed returned by our handler; that's expected

    // After watch exits, the job was claimed by drain_available(limit). in_flight
    // must have it, and pending must be zero.
    assert_eq!(backend.pending_count().expect("pending after watch"), 0);
}

// watch() delivers a job written AFTER the watcher attaches, exercising the
// observer wake path (INSERT event → wake → drain_available(limit)).
#[test]
fn pk_watch_fires_on_post_attach_enqueue() {
    use std::sync::mpsc;

    let storage = make_storage();
    let storage_dyn: Arc<dyn persistence_kit::storage::Storage> = storage;
    let backend = Arc::new(PersistenceKitBackend::new(Arc::clone(&storage_dyn)));

    let (tx, rx) = mpsc::sync_channel::<queuekit::Job>(4);
    let b_watch = Arc::clone(&backend);

    let watcher_thread = std::thread::spawn(move || {
        b_watch.watch(Box::new(move |job, _session| {
            let _ = tx.send(job.clone());
            Err(queuekit::QueueError::WatcherFailed("test stop".to_string()))
        }))
    });

    // Give the watcher a moment to subscribe before we write.
    // 20 ms is plenty — InMemoryStorage observer subscription is synchronous.
    std::thread::sleep(Duration::from_millis(20));

    // Write a job AFTER the watcher is running.
    backend.write(&test_job(42)).expect("write after attach");

    let delivered = rx.recv_timeout(Duration::from_secs(5))
        .expect("watch did not fire within 5 s after enqueue");

    assert_eq!(delivered.id.0, "job-0042");

    watcher_thread.join()
        .expect("watcher thread panicked")
        .ok();

    assert_eq!(backend.pending_count().expect("pending after watch"), 0);
}

// ---------------------------------------------------------------------------
// Unreadable stored extensions (QUEUEKIT_SPEC I-6, B-6)
//
// A stored job whose `extensions` text does not parse is refused with
// `DecodingFailed`; it is never handed out with an empty map. The drain claims
// before it decodes, so the refused job is already claimed: the same
// serializable claim retires it to status "done", signal_status "blocked",
// and it is never handed out or re-run.
// ---------------------------------------------------------------------------

fn unreadable_ext_job(i: u64, stream: &str) -> Job {
    let mut job = test_job(i);
    job.stream_id = StreamId(stream.to_string());
    let mut ext = Map::new();
    ext.insert("k".to_string(), serde_json::Value::String(format!("v{i}")));
    job.extensions = ext;
    job
}

fn unreadable_ext_id_pred(id: &JobId) -> persistence_kit::StoragePredicate {
    persistence_kit::StoragePredicate::Eq(
        persistence_kit::Column::new(QUEUE_KIT_TABLE_NAME, "id"),
        persistence_kit::types::TypedValue::Text(id.0.clone()),
    )
}

fn unreadable_ext_corrupt(storage: &InMemoryStorage, id: &JobId, text: &str) {
    use persistence_kit::Storage;
    let mut values = std::collections::BTreeMap::new();
    values.insert(
        "extensions".to_string(),
        persistence_kit::types::TypedValue::Text(text.to_string()),
    );
    let n = storage
        .row_store()
        .update(QUEUE_KIT_TABLE_NAME, values, &unreadable_ext_id_pred(id))
        .expect("corrupt");
    assert_eq!(n, 1, "the fixture corrupts one row");
}

fn unreadable_ext_raw(
    storage: &InMemoryStorage,
    id: &JobId,
    column: &str,
) -> Option<persistence_kit::types::TypedValue> {
    use persistence_kit::Storage;
    storage
        .row_store()
        .query(QUEUE_KIT_TABLE_NAME, Some(&unreadable_ext_id_pred(id)), &[], None, None)
        .expect("raw read")
        .into_iter()
        .next()
        .expect("row")
        .get(column)
        .cloned()
}

fn unreadable_ext_drain_retires(stream_scoped: bool) {
    use persistence_kit::types::TypedValue;
    let storage = make_storage();
    let backend = PersistenceKitBackend::new(storage.clone());
    let stream = StreamId("unreadable-ext".to_string());
    let good = unreadable_ext_job(1, &stream.0);
    let bad = unreadable_ext_job(2, &stream.0);
    backend.write(&good).expect("write good");
    backend.write(&bad).expect("write bad");
    unreadable_ext_corrupt(&storage, &bad.id, "{not json");

    let drain = |b: &PersistenceKitBackend| {
        if stream_scoped {
            b.drain_available_for_stream(&stream, 100_000).expect("drain stream")
        } else {
            b.drain_available(100_000).expect("drain")
        }
    };
    let drained = drain(&backend);
    let ids: Vec<String> = drained.iter().map(|(j, _)| j.id.0.clone()).collect();
    assert_eq!(ids, vec![good.id.0.clone()], "only the readable job is handed out");
    assert_eq!(drained[0].0.extensions, good.extensions, "extensions intact");

    assert_eq!(
        unreadable_ext_raw(&storage, &bad.id, "status"),
        Some(TypedValue::Text("done".to_string())),
        "the refused job is retired"
    );
    assert_eq!(
        unreadable_ext_raw(&storage, &bad.id, "signal_status"),
        Some(TypedValue::Text(ObservationStatus::Blocked.raw().to_string())),
        "recorded as blocked"
    );
    assert_eq!(
        unreadable_ext_raw(&storage, &bad.id, "extensions"),
        Some(TypedValue::Text("{not json".to_string())),
        "the stored text is kept as it was"
    );

    assert!(drain(&backend).is_empty(), "never handed out again");
    assert_eq!(
        backend.reclaim_in_flight_for_stream(&stream).expect("reclaim"),
        1,
        "only the readable job is still in flight to reclaim"
    );
    let after = backend.drain_available_for_stream(&stream, 100_000).expect("drain after reclaim");
    let ids: Vec<String> = after.iter().map(|(j, _)| j.id.0.clone()).collect();
    assert_eq!(ids, vec![good.id.0.clone()], "the reclaim re-runs the readable job only");
    let in_flight: Vec<String> = backend.in_flight().expect("in_flight").iter().map(|j| j.id.0.clone()).collect();
    assert_eq!(in_flight, vec![good.id.0.clone()], "inspection skips the refused job");
}

#[test]
fn unreadable_extensions_drain_retires_the_claimed_job() {
    unreadable_ext_drain_retires(false);
}

#[test]
fn unreadable_extensions_stream_drain_retires_the_claimed_job() {
    unreadable_ext_drain_retires(true);
}

#[test]
fn unreadable_extensions_are_refused_with_decoding_failed() {
    let storage = make_storage();
    let backend = PersistenceKitBackend::new(storage.clone());
    for (i, text) in [(7u64, "{not json"), (8u64, "[1,2]")] {
        let job = unreadable_ext_job(i, "unreadable-ext");
        backend.write(&job).expect("write");
        unreadable_ext_corrupt(&storage, &job.id, text);
        use persistence_kit::Storage;
        let row = storage
            .row_store()
            .query(QUEUE_KIT_TABLE_NAME, Some(&unreadable_ext_id_pred(&job.id)), &[], None, None)
            .expect("raw read")
            .into_iter()
            .next()
            .expect("row");
        match PersistenceKitBackend::decode_row(&row) {
            Err(QueueError::DecodingFailed(msg)) => {
                assert!(msg.contains(&job.id.0), "the error names the job: {msg}");
            }
            other => panic!("{text}: expected DecodingFailed, got {other:?}"),
        }
    }
    // A readable row decodes to the job written.
    let good = unreadable_ext_job(9, "unreadable-ext");
    backend.write(&good).expect("write good");
    use persistence_kit::Storage;
    let row = storage
        .row_store()
        .query(QUEUE_KIT_TABLE_NAME, Some(&unreadable_ext_id_pred(&good.id)), &[], None, None)
        .expect("raw read")
        .into_iter()
        .next()
        .expect("row");
    let decoded = PersistenceKitBackend::decode_row(&row).expect("readable row decodes");
    assert_eq!(decoded.extensions, good.extensions);
    // Stored text is read as decode_row reads it (QUEUEKIT_SPEC I-6):
    // the first of duplicate keys, and no value past coding path 100 counted
    // from the stored object.
    let nest = |n: usize| format!(r#"{{"k":{}{}}}"#, "[".repeat(n), "]".repeat(n));
    for (i, text, readable) in [
        (10u64, r#"{"k":1,"k":2}"#.to_string(), true),
        (11u64, nest(100), true),
        (12u64, nest(101), false),
    ] {
        let job = unreadable_ext_job(i, "unreadable-ext");
        backend.write(&job).expect("write");
        unreadable_ext_corrupt(&storage, &job.id, &text);
        let row = storage
            .row_store()
            .query(QUEUE_KIT_TABLE_NAME, Some(&unreadable_ext_id_pred(&job.id)), &[], None, None)
            .expect("raw read")
            .into_iter()
            .next()
            .expect("row");
        let read = PersistenceKitBackend::decode_row(&row);
        assert_eq!(read.is_ok(), readable, "stored extensions {i}");
        if i == 10 {
            assert_eq!(read.unwrap().extensions["k"], 1);
        }
    }
}

/// A refused row whose stored id is not text (a row written around the
/// backend) is retired like any other, guarded on the id value as stored: two
/// drains both succeed, neither hands it out, and a reclaim finds nothing to
/// re-run. (An empty id cannot be written through the store: the row-key
/// derivation refuses an empty primary key.)
#[test]
fn unreadable_extensions_non_text_id_is_retired() {
    use persistence_kit::types::TypedValue;
    use persistence_kit::Storage;
    let storage = make_storage();
    let backend = PersistenceKitBackend::new(storage.clone());
    let mut row = std::collections::BTreeMap::new();
    for (k, v) in [
        ("id", TypedValue::Int(7)),
        ("stream_id", TypedValue::Text("unreadable-ext".to_string())),
        ("physical_time", TypedValue::Int(1_780_000_000_000)),
        ("logical_count", TypedValue::Int(0)),
        ("node_id", TypedValue::Int(1)),
        ("priority", TypedValue::Int(50)),
        ("status", TypedValue::Text("new".to_string())),
        ("payload", TypedValue::Blob(b"p".to_vec())),
        ("extensions", TypedValue::Text("{}".to_string())),
    ] {
        row.insert(k.to_string(), v);
    }
    storage.row_store().insert(QUEUE_KIT_TABLE_NAME, row).expect("raw insert");
    assert!(backend.drain_available(100_000).expect("first drain").is_empty());
    assert!(backend.drain_available(100_000).expect("second drain").is_empty());
    let id_pred = persistence_kit::StoragePredicate::Eq(
        persistence_kit::Column::new(QUEUE_KIT_TABLE_NAME, "id"),
        TypedValue::Int(7),
    );
    let stored = storage
        .row_store()
        .query(QUEUE_KIT_TABLE_NAME, Some(&id_pred), &[], None, None)
        .expect("raw read");
    assert_eq!(stored[0].get("status"), Some(&TypedValue::Text("done".to_string())));
    assert_eq!(
        backend
            .reclaim_in_flight_for_stream(&StreamId("unreadable-ext".to_string()))
            .expect("reclaim"),
        0
    );
}
