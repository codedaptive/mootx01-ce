// codechi:test rit
//! The SQLite signals queue survives a scheduler restart, and its streams
//! stay isolated.
//! Past 150 lines: `f7_sqlite_queue_survives_scheduler_drop_and_streams_are_isolated` is one
//! 120-line test, moved whole.

use std::sync::Arc;

use genius_locus_kit::{SchedulerNoopDispatcher, SerialLaneScheduler};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use queuekit::{HLC, Job, JobId, ObservationStatus, PersistenceKitBackend, QueueBackend, QueueKit, StreamId};
use substrate_types::hlc::HLCGenerator;
use uuid::Uuid;

use super::support::NOW_NS;

// ── Test 7: SQLite crash-durability and stream isolation ─────────

/// Parity gate for recall-driven dreaming  crash-durability invariant.
///
/// Two properties are verified:
///
/// **Crash durability** — a job sent to the shared `queue.sqlite`
/// (stream "signals") survives a scheduler drop-and-reopen. A new
/// scheduler wired to the same SQLite-backed QueueKit claims and
/// processes the orphaned job on its next `drain_lane` call.
///
/// **Stream isolation** — a job sent on stream "encode" to the same
/// SQLite database is NOT claimed by the signals drainer
/// (`drain_for_stream("signals")`). After the signals drainer runs,
/// the encode job remains available in the queue.
///
/// Swift parity: mirrors `StandingSignalScheduler` crash-durability
/// property described in serialized standing-signal scheduling:
/// "SQLite estates get durable standing-signal queuing; a process restart
/// must not lose pending signal jobs."
#[test]
fn f7_sqlite_queue_survives_scheduler_drop_and_streams_are_isolated() {
    // ── Build a SQLite-backed QueueKit. ──
    // A scratch directory of its own so parallel test runs do not share
    // state; it goes with the file's sidecars on pass and on panic.
    let scratch = crate::scratch::ScratchDir::new("signal-crash");
    let db_path = scratch.join("queue.sqlite");
    let estate_id = Uuid::new_v4();
    let cfg = EstateConfiguration::new(
        estate_id,
        BackendConfiguration::Sqlite {
            path: db_path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage =
        SqliteStorage::new(cfg).expect("SqliteStorage::new must succeed for crash-durability test");
    // Coerce to Arc<dyn Storage> so PersistenceKitBackend::new accepts it.
    // All three QueueKit backends (initial, reopen, isolation drain) share this
    // same Arc, which is safe: SqliteStorage uses WAL-mode SQLite internally
    // and serializes concurrent reads/writes through the connection.
    let storage_arc: Arc<dyn Storage> = Arc::new(storage);
    PersistenceKitBackend::open_schema(storage_arc.as_ref())
        .expect("open_schema must succeed");
    let backend = PersistenceKitBackend::new(Arc::clone(&storage_arc));
    let queue: QueueKit<Box<dyn QueueBackend>> = QueueKit::new(Box::new(backend));

    // ── Part 1: crash-durability. ──
    // Directly send a signals-stream job to the SQLite queue (simulating a
    // prior scheduler that enqueued a job and then crashed before draining).
    // The envelope encodes a Diagnostic emission — chosen because it exercises
    // the full decode path and does not require a live dispatcher to route.
    let signals_payload = serde_json::to_vec(&serde_json::json!({
        "signal_id": "crash-test-signal",
        "class_tag": "diagnostic",
        "diagnostic_title": "crash-survived",
        "diagnostic_detail": "recovered from simulated crash",
        "diagnostic_observed_at_nanos": NOW_NS,
    }))
    .expect("payload serialization cannot fail");

    let crashed_job = Job {
        id: JobId(Uuid::new_v4().simple().to_string()),
        stream_id: StreamId("signals".to_string()),
        submitted_at: HLC { physical_time: 1_700_000_000_000, logical_count: 0, node_id: 1 },
        priority: 50,
        payload: signals_payload,
        extensions: serde_json::Map::new(),
    };
    queue.send(&crashed_job).expect("send crashed_job must succeed");

    // ── Part 2: stream isolation. ──
    // Send a job on stream "encode" to the SAME SQLite queue.
    // The signals drainer must NOT claim this job.
    let encode_job_id = JobId(Uuid::new_v4().simple().to_string());
    let encode_job = Job {
        id: encode_job_id.clone(),
        stream_id: StreamId("encode".to_string()),
        submitted_at: HLC { physical_time: 1_700_000_000_001, logical_count: 0, node_id: 1 },
        priority: 50,
        payload: b"encode-payload".to_vec(),
        extensions: serde_json::Map::new(),
    };
    queue.send(&encode_job).expect("send encode_job must succeed");

    // ── Reopen: build a fresh scheduler on the same SQLite queue. ──
    // Simulates a process restart: same database, new scheduler instance.
    // Share the storage_arc so both schedulers reference the same SQLite file.
    let backend2 = PersistenceKitBackend::new(Arc::clone(&storage_arc));
    let queue2: QueueKit<Box<dyn QueueBackend>> = QueueKit::new(Box::new(backend2));
    let hlc2 = HLCGenerator::new(1);
    let mut s2 = SerialLaneScheduler::new(
        "crash-durability-estate".to_string(),
        SchedulerNoopDispatcher,
        queue2,
        None,
        hlc2,
    );

    // Tick with a now_nanos that would not fire any registered signals
    // (no signals registered — tick only drains the queue, which is the
    // crash-recovery path we're testing).
    s2.tick(NOW_NS + 1_000).expect("tick");

    // ── Verify crash-durability. ──
    // The orphaned signals job must have been claimed and drained. The
    // scheduler has no registered signal for "crash-test-signal", so the
    // outcome is not reflected in report() — but the drain_history shows
    // the job was processed.
    let history = s2.drain_history();
    assert_eq!(
        history.len(),
        1,
        "signals drainer must claim the orphaned job from the prior scheduler"
    );
    assert_eq!(history[0].1, "diagnostic", "drained job must decode as a diagnostic emission");

    // ── Verify stream isolation. ──
    // Drain the queue directly with the "encode" stream to confirm the
    // encode job is still available (the signals drainer did not consume it).
    // Re-open a third backend view of the same SQLite file.
    let backend3 = PersistenceKitBackend::new(Arc::clone(&storage_arc));
    let queue3: QueueKit<Box<dyn QueueBackend>> = QueueKit::new(Box::new(backend3));
    let encode_stream = StreamId("encode".to_string());
    let claimed = queue3
        .drain_for_stream(&encode_stream, 100_000, 0.0)
        .expect("drain_for_stream(encode) must succeed");
    assert_eq!(
        claimed.len(),
        1,
        "encode job must still be in the queue after signals drainer ran"
    );
    assert_eq!(
        claimed[0].0.id.0, encode_job_id.0,
        "encode job ID must match what was sent"
    );
    // Reply Done to clean up.
    queue3
        .reply(&claimed[0].0.id, ObservationStatus::Done, vec![])
        .expect("reply encode job Done");
}
