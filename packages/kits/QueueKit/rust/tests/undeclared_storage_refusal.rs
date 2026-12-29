// codechi:test rit
//! A storage refusal on an undeclared table surfaces as a `QueueError`, never as an empty
//! queue, a zero count or a `None` (QUEUEKIT_SPEC B-9 and § 6).
//!
//! Rust twin of the Swift suite `UndeclaredStorageRefusalTests.swift`. The two suites
//! assert the same vectors, one test per operation, with the same expected error case for
//! each, and each Rust test carries its Swift twin's name in snake_case (R-14, R-260): Swift
//! `backendWriteIsWriteFailed` is Rust `backend_write_is_write_failed`.
//!
//! The opening contract: a Storage instance serves row operations only on the tables
//! declared on that instance (`Storage::open` with the kit's `SchemaDeclaration` to create,
//! `Storage::open_existing` to attach; `PersistenceKitBackend::open_schema` is QueueKit's
//! create form). PersistenceKit push 2 makes every backend refuse a row operation on an
//! undeclared table. QueueKit's side of that contract, for a call that reaches a row:
//! - `write` and `write_batch` (and the facade's `send` and `send_batch`) map the refusal
//!   to `QueueError::WriteFailed`;
//! - every other `PersistenceKitBackend` operation, every `QueueCheckpointStore` row
//!   operation, and the facade's `drain`, `drain_for_stream`, `reply` and `reply_session`
//!   map it to `QueueError::BackendUnavailable`, with a message that names
//!   `queuekit_jobs`.
//!
//! Why these tests are real before push 2: the in-memory backend already refuses a row
//! operation on a table it has never been told about (`invalidQuery`, "table queuekit_jobs
//! not found"). Each test mounts the backend on an `InMemoryStorage` on which the QueueKit
//! schema is never opened and passes inputs that reach a row (a nonzero limit, a non-empty
//! batch or id list), so its call reaches that refusal. The positive test opens the schema
//! on the same instance and shows `write` and `pending_count` then succeed, so the
//! refusals come from the missing declaration and not from the fixture.
//!
//! Calls that never touch the table are left out: `acquire_drain_lease` and
//! `is_persistent` (no table access), `with_deferred_checkpoints` (a WAL setting around the
//! caller's block, no row operation), and the zero-row inputs that return early (a zero
//! limit, an empty batch, no ids, no checkpoint writes).

use std::sync::Arc;
use std::time::Duration;

use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration};
use queuekit::persistencekit::PersistenceKitBackend;
use queuekit::{
    CheckpointPrecondition, Job, JobId, ObservationStatus, QueueBackend, QueueCheckpointStore,
    QueueCheckpointWrite, QueueError, QueueKit, StreamId, HLC, QUEUE_KIT_TABLE_NAME,
};
use serde_json::Map;

/// An in-memory storage on which the QueueKit schema is never opened.
fn undeclared_storage() -> Arc<InMemoryStorage> {
    Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::InMemory,
    )))
}

/// A backend mounted on an undeclared storage.
fn undeclared_backend() -> PersistenceKitBackend {
    PersistenceKitBackend::new(undeclared_storage())
}

/// A checkpoint store over an undeclared storage. `QueueCheckpointStore::new` only
/// downcasts the backend, so it succeeds; the refusal comes at the first row operation.
fn undeclared_checkpoints() -> QueueCheckpointStore {
    let queue = QueueKit::new(undeclared_backend());
    QueueCheckpointStore::new(&queue).expect("checkpoint store mounts without a row operation")
}

fn stream() -> StreamId {
    StreamId("refusal-stream".into())
}

fn job(n: i64) -> Job {
    Job {
        id: JobId(format!("job-{n}")),
        stream_id: stream(),
        submitted_at: HLC { physical_time: 1_700_000_000_000 + n, logical_count: 0, node_id: 1 },
        priority: 50,
        payload: b"payload".to_vec(),
        extensions: Map::new(),
    }
}

fn stamp() -> HLC {
    HLC { physical_time: 1, logical_count: 0, node_id: 1 }
}

/// Asserts a `WriteFailed` refusal.
fn assert_write_failed<T: std::fmt::Debug>(result: Result<T, QueueError>) {
    assert!(
        matches!(result, Err(QueueError::WriteFailed(_))),
        "expected WriteFailed, got {result:?}"
    );
}

/// Asserts a `BackendUnavailable` refusal whose message names the undeclared table.
fn assert_backend_unavailable<T: std::fmt::Debug>(result: Result<T, QueueError>) {
    match result {
        Err(QueueError::BackendUnavailable(msg)) => assert!(
            msg.contains(QUEUE_KIT_TABLE_NAME),
            "BackendUnavailable message does not name {QUEUE_KIT_TABLE_NAME}: {msg}"
        ),
        other => panic!("expected BackendUnavailable naming {QUEUE_KIT_TABLE_NAME}, got {other:?}"),
    }
}

// ── QueueBackend writes ──────────────────────────────────────────────────

#[test]
fn backend_write_is_write_failed() {
    assert_write_failed(undeclared_backend().write(&job(1)));
}

#[test]
fn backend_write_batch_is_write_failed() {
    assert_write_failed(undeclared_backend().write_batch(&[job(1), job(2)]));
}

// ── QueueBackend claims and completion ───────────────────────────────────

#[test]
fn backend_drain_available_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_backend().drain_available(10));
}

#[test]
fn backend_drain_available_stream_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_backend().drain_available_for_stream(&stream(), 10));
}

#[test]
fn backend_complete_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_backend().complete(
        &JobId("job-1".into()),
        ObservationStatus::Done,
        Vec::new(),
    ));
}

#[test]
fn backend_complete_batch_is_backend_unavailable() {
    assert_backend_unavailable(
        undeclared_backend().complete_batch(&[(JobId("job-1".into()), ObservationStatus::Done)]),
    );
}

#[test]
fn backend_complete_session_is_backend_unavailable() {
    assert_backend_unavailable(
        undeclared_backend()
            .complete_session(&queuekit::SessionId("session-1".into()), ObservationStatus::Done),
    );
}

#[test]
fn backend_reclaim_in_flight_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_backend().reclaim_in_flight_for_stream(&stream()));
}

#[test]
fn backend_release_jobs_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_backend().release_jobs(&[JobId("job-1".into())]));
}

#[test]
fn backend_purge_completed_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_backend().purge_completed(&stream(), 1_700_000_000_005, 10));
}

// ── QueueBackend counts ──────────────────────────────────────────────────

#[test]
fn backend_pending_count_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_backend().pending_count());
}

#[test]
fn backend_pending_count_stream_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_backend().pending_count_for_stream(&stream()));
}

#[test]
fn backend_in_flight_count_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_backend().in_flight_count());
}

#[test]
fn backend_in_flight_count_stream_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_backend().in_flight_count_for_stream(&stream()));
}

#[test]
fn backend_outstanding_count_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_backend().outstanding_count());
}

#[test]
fn backend_outstanding_count_stream_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_backend().outstanding_count_for_stream(&stream()));
}

// ── QueueBackend inspection reads and latches ────────────────────────────

#[test]
fn backend_in_flight_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_backend().in_flight());
}

#[test]
fn backend_completed_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_backend().completed(None));
}

#[test]
fn backend_live_jobs_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_backend().live_jobs(&stream()));
}

#[test]
fn backend_watch_is_backend_unavailable() {
    // The initial drain runs before the blocking wait, so the refusal ends `watch`
    // at once; the handler is never called.
    assert_backend_unavailable(undeclared_backend().watch(Box::new(|_, _| Ok(()))));
}

// ── QueueKit facade over the backend ─────────────────────────────────────

/// A facade over a backend mounted on an undeclared storage.
fn undeclared_queue() -> QueueKit<PersistenceKitBackend> {
    QueueKit::new(undeclared_backend())
}

#[test]
fn facade_await_drain_is_backend_unavailable() {
    // The first poll fails, so neither duration is waited out.
    assert_backend_unavailable(
        undeclared_queue().await_drain(Duration::from_millis(1), Duration::from_millis(50)),
    );
}

#[test]
fn facade_await_drain_stream_is_backend_unavailable() {
    // The first poll fails, so neither duration is waited out.
    assert_backend_unavailable(undeclared_queue().await_drain_for_stream(
        &stream(),
        Duration::from_millis(1),
        Duration::from_millis(50),
    ));
}

#[test]
fn facade_send_is_write_failed() {
    assert_write_failed(undeclared_queue().send(&job(1)));
}

#[test]
fn facade_send_batch_is_write_failed() {
    assert_write_failed(undeclared_queue().send_batch(&[job(1), job(2)]));
}

#[test]
fn facade_drain_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_queue().drain(10, 0.0));
}

#[test]
fn facade_drain_stream_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_queue().drain_for_stream(&stream(), 10, 0.0));
}

#[test]
fn facade_reply_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_queue().reply(
        &JobId("job-1".into()),
        ObservationStatus::Done,
        Vec::new(),
    ));
}

#[test]
fn facade_reply_session_is_backend_unavailable() {
    // On PersistenceKitBackend `reply_session` takes the batch fast path, so the
    // refusal comes from the row operation and not from the 0 fallback.
    assert_backend_unavailable(
        undeclared_queue()
            .reply_session(&queuekit::SessionId("session-1".into()), ObservationStatus::Done),
    );
}

// ── QueueCheckpointStore ─────────────────────────────────────────────────

#[test]
fn checkpoint_read_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_checkpoints().read(&JobId("cp".into()), &stream()));
}

#[test]
fn checkpoint_compare_and_swap_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_checkpoints().compare_and_swap(
        &JobId("cp".into()),
        &stream(),
        None,
        b"first",
        stamp(),
    ));
}

#[test]
fn checkpoint_commit_is_backend_unavailable() {
    let write = QueueCheckpointWrite {
        id: JobId("cp".into()),
        stream: stream(),
        precondition: CheckpointPrecondition::Payload(None),
        payload: Some(b"first".to_vec()),
    };
    assert_backend_unavailable(undeclared_checkpoints().commit(&[write], stamp()));
}

#[test]
fn checkpoint_delete_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_checkpoints().delete(&JobId("cp".into()), &stream()));
}

#[test]
fn checkpoint_payloads_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_checkpoints().payloads(&stream()));
}

#[test]
fn checkpoint_payloads_by_id_is_backend_unavailable() {
    assert_backend_unavailable(
        undeclared_checkpoints().payloads_by_id(&stream(), &[JobId("cp".into())]),
    );
}

#[test]
fn checkpoint_payloads_prefix_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_checkpoints().payloads_with_prefix(&stream(), "cp"));
}

#[test]
fn checkpoint_has_checkpoint_is_backend_unavailable() {
    assert_backend_unavailable(undeclared_checkpoints().has_checkpoint(&stream(), "cp"));
}

// ── Positive control ─────────────────────────────────────────────────────

#[test]
fn open_schema_on_same_instance_then_write_and_count_succeed() {
    let storage = undeclared_storage();
    PersistenceKitBackend::open_schema(storage.as_ref()).expect("open_schema");
    let backend = PersistenceKitBackend::new(storage);
    backend.write(&job(1)).expect("write after open_schema");
    assert_eq!(backend.pending_count().expect("pending_count after open_schema"), 1);
}
