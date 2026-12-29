//! The content-reference encode pipeline.
//!
//! Shares the per-estate queue.sqlite and the "encode" stream with the legacy
//! `Corpus` pipeline, so one estate has one encode drainer. Jobs carry a
//! `ContentIndexJob` (id/revision/digest/cursor): Drawer change references,
//! never text. The drain worker resolves the current text by ID from the
//! engine's `CorpusContentSource` at work time.
//!
//! Stale handling: a job whose (revision, digest) no longer matches the
//! current record is DROPPED as done — the newer revision has (or will
//! have) its own job.
//!
//! Busy handling: a busy or locked store (another connection holds the
//! SQLite write lock — a bulk import writing its batches) is not a job
//! failure. The job is returned to the pending frontier, costs none of its
//! attempt budget, and the worker pauses with a bounded doubling backoff
//! (`CONTENT_DRAIN_BUSY_BACKOFF_INITIAL` .. `CONTENT_DRAIN_BUSY_BACKOFF_MAX`)
//! before claiming again. Later jobs for the same content in the same batch
//! wait behind it so per-content order holds.
//!
//! Every other failure retries in place up to `CONTENT_INGEST_MAX_ATTEMPTS`,
//! then replies `Blocked` so the queue never wedges (AT-LEAST-ONCE;
//! `process_job` is idempotent on checkpoints). `Blocked` is terminal in the
//! queue: nothing re-drives that job. The engine remembers the content ID
//! (`CorpusContentEngine::ingest_blocked_owed`) so the drain status can
//! report the record as owed until it is indexed — by an explicit reindex
//! sweep, which re-enqueues every record the index state does not cover.

use crate::carried_claim_limit::CarriedClaimLimit;
use crate::content_drain_claim_limit::content_drain_claim_limit;
use crate::content_engine::{ContentIndexJob, ContentIndexJobKind, CorpusContentEngine, DrainWrites};
use crate::error::{CorpusKitError, CorpusKitResult};
use crate::index_state_store::CorpusIndexState;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, SqliteStorage};
use queuekit::{
    wall_now_secs, DrainLease, Job, JobId, ObservationStatus, PersistenceKitBackend, QueueBackend,
    QueueError, QueueKit, StreamId, DRAIN_LEASE_HEARTBEAT_SECS,
};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// `ContentQueue`, the engine's queue facade type. Lives in `content_engine_queue/content_queue.rs`.
mod content_queue;
use content_queue::ContentQueue;

/// `DrainTimers`, the drain worker's lease timers. Lives in `content_engine_queue/drain_timers.rs`.
mod drain_timers;
use drain_timers::DrainTimers;

/// The engine queue write accounting the drain waiter reads. Lives in `content_engine_queue/content_terminal_completions.rs`.
mod content_terminal_completions;
use content_terminal_completions::ContentTerminalCompletions;

/// Mounting the ingest queue and its drain worker. Lives in `content_engine_queue/mount_ingest_queue.rs`.
mod mount_ingest_queue;

/// `CorpusContentEngine::weak_ingest_queue`. Lives in `content_engine_queue/weak_ingest_queue.rs`.
#[cfg(feature = "test-seams")]
mod weak_ingest_queue;

/// The drain pass and its busy-failure bookkeeping: `content_engine_queue/` `drain_busy_progress.rs`, `drain_content_pass.rs`, `content_drain_pass.rs`.
mod drain_busy_progress;
mod drain_content_pass;
mod content_drain_pass;
use content_drain_pass::content_drain_pass;

// The public constants, functions and types, one per file in `content_engine_queue/`.
mod content_drain_busy_backoff_initial;
mod content_drain_busy_backoff_max;
mod content_drain_claim_limit;
mod content_drain_pass_type;
mod content_encode_stream_id;
mod content_ingest_max_attempts;
mod content_queue_state;
mod drain_await_error;
mod join_unless_current;
mod next_busy_backoff;
pub use content_drain_busy_backoff_initial::CONTENT_DRAIN_BUSY_BACKOFF_INITIAL;
pub use content_drain_busy_backoff_max::CONTENT_DRAIN_BUSY_BACKOFF_MAX;
pub use content_drain_claim_limit::CONTENT_DRAIN_CLAIM_LIMIT;
pub use content_encode_stream_id::content_encode_stream_id;
pub use content_ingest_max_attempts::CONTENT_INGEST_MAX_ATTEMPTS;
pub(crate) use content_drain_pass_type::ContentDrainPass;
pub(crate) use content_queue_state::ContentQueueState;
pub(crate) use drain_await_error::drain_await_error;
pub(crate) use join_unless_current::join_unless_current;
pub(crate) use next_busy_backoff::next_busy_backoff;

// Module-private items, one per file in `content_engine_queue/`.
mod content_pass_end;
mod content_queue_store_id;
mod drain_now;
mod run_content_drain_loop;
use content_pass_end::ContentPassEnd;
use content_queue_store_id::content_queue_store_id;
use drain_now::drain_now;
use run_content_drain_loop::run_content_drain_loop;

#[cfg(any(test, feature = "test-seams"))]
mod drain_lease_trace;
#[cfg(any(test, feature = "test-seams"))]
mod drain_lease_trace_snapshot;
#[cfg(feature = "test-seams")]
mod set_drain_lease_observer;
#[cfg(test)]
mod wait_for_drain_lease;
#[cfg(any(test, feature = "test-seams"))]
pub(crate) use drain_lease_trace::DrainLeaseTrace;
#[cfg(any(test, feature = "test-seams"))]
pub use drain_lease_trace_snapshot::DrainLeaseTraceSnapshot as ContentDrainLeaseObservation;

// `impl CorpusContentEngine` methods, one method or method pair per file, and `impl Drop`.
mod await_ingest_drain;
mod await_ingest_drain_within;
mod corpus_content_engine_drop;
mod drain_claimed_batch;
mod drain_content_queue_once;
#[cfg(test)]
mod drain_content_with_queue;
mod drop_ingest_queue;
mod encode_lease_dir;
mod enqueue_change;
mod enqueue_change_batch;
mod ingest_queue_depth;
mod live_encode_content_ids;
mod withhold_failed_keyword_content;

#[cfg(test)]
mod tests;
