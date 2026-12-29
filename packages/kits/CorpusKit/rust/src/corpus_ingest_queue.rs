// corpus_ingest_queue.rs — the Corpus-owned ingest pipeline.
//
// CorpusKit is a standalone database substrate. A Corpus queues, drains, and
// encodes its own content with no orchestrator: `enqueue_ingest` puts an
// IngestJob on the corpus's dedicated QueueKit, and a foreground poll worker
// pulls every currently-available job each pass and ingests the whole batch via
// `ingest_batch` (cross-document parallel compute, serial batched writes — the
// bounded worker pool). Encoding lives here, so every SDK consumer (CorpusKit-direct, no GLK)
// gets multi-core encode. GeniusLocusKit is orchestration only: it enqueues work and, via
// `on_encoded`, coordinates the LocusKit room rollup for the encoded drawers before their jobs
// are replied terminal, stamping its rows with the encode-end instant the callback carries.
// It never performs the encode.
//
// The encode queue is the shared per-estate encrypted queue: a PersistenceKitBackend over
// `queue.sqlite` beside the estate (derived via `EstateConfiguration.queue_sibling("queue.sqlite")`),
// so it is encrypted with the estate and never plaintext on disk. The encode stream is isolated by
// `stream_id = "encode"`, so other streams (for example a dreaming drainer) can share the same
// queue.sqlite without claiming encode jobs. The drain lease is the QueueKit `DrainLease`, keyed on
// `stream = "encode"`, and drains use the stream-scoped `drain_for_stream`.
//
// The drain is a poll loop: drain the whole available batch, ingest it with `ingest_batch`,
// read the drain clock once and fire `on_encoded` with that encode-end instant, reply
// terminal, then sleep. The latency floor is the ~15 ms idle interval,
// and parallelism is cross-document within one corpus. There is no process-global cross-estate cap.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};
use std::thread::JoinHandle;
use std::time::Duration;

use queuekit::{
    DrainLease, Job, JobId, ObservationStatus, PersistenceKitBackend, QueueBackend,
    QueueKit, StreamId, DRAIN_LEASE_HEARTBEAT_SECS, DRAIN_LEASE_TTL_SECS, wall_now_secs,
};
use serde::{Deserialize, Serialize};
use substrate_types::hlc::HLC;

use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::storage::BackendConfiguration;

use crate::content_engine::epoch_millis;
use crate::corpus::Corpus;
use crate::error::{CorpusKitError, CorpusKitResult};
use crate::sleep_unless_stopped;

// One item, or one group of `impl Corpus` methods, per file in `corpus_ingest_queue/`.
mod entered_holding;
mod ingest_queue_state;
mod on_encoded;
pub(crate) use entered_holding::entered_holding;
pub(crate) use ingest_queue_state::IngestQueueState;
pub(crate) use on_encoded::OnEncoded;

#[cfg(any(test, feature = "test-seams"))]
mod ingest_failure_hook;
#[cfg(any(test, feature = "test-seams"))]
pub(crate) use ingest_failure_hook::IngestFailureHook;

#[cfg(test)]
mod fire_ingest_attempt_hook;
#[cfg(test)]
mod ingest_attempt_hook;
#[cfg(test)]
mod standby_trace;
#[cfg(test)]
pub(crate) use fire_ingest_attempt_hook::fire_ingest_attempt_hook;
#[cfg(test)]
use ingest_attempt_hook::INGEST_ATTEMPT_HOOK;
#[cfg(test)]
use standby_trace::StandbyTrace;

// Module-private items.
mod drain_telemetry_now;
mod encode_stream_id;
mod generate_job_id;
mod import_stream_id;
mod ingest_drain_claim_limit;
mod ingest_job;
mod ingest_job_codec;
mod ingest_max_attempts;
mod ingest_queue;
mod ingest_queue_store_id;
mod iso8601_to_millis;
mod millis_to_iso8601;
mod run_import_drain_loop;
mod run_ingest_drain_loop;
use drain_telemetry_now::drain_telemetry_now;
use encode_stream_id::encode_stream_id;
use generate_job_id::generate_job_id;
use import_stream_id::import_stream_id;
use ingest_drain_claim_limit::INGEST_DRAIN_CLAIM_LIMIT;
use ingest_job::IngestJob;
use ingest_max_attempts::INGEST_MAX_ATTEMPTS;
use ingest_queue::IngestQueue;
use ingest_queue_store_id::ingest_queue_store_id;
use iso8601_to_millis::iso8601_to_millis;
use millis_to_iso8601::millis_to_iso8601;
use run_import_drain_loop::run_import_drain_loop;
use run_ingest_drain_loop::run_ingest_drain_loop;

// `impl Corpus` methods, one method or behaviour per file, and `impl Drop`.
mod await_ingest_drain;
mod await_ingest_drain_within;
mod corpus_drop;
mod drain_import_with_queue;
mod drain_ingest_queue_once;
mod drain_with_queue;
mod drop_ingest_queue;
mod enqueue_ingest;
mod enqueue_ingest_batch;
mod enqueue_ingest_batch_import;
mod import_queue_depth;
mod ingest_failure_active;
mod ingest_one;
mod ingest_one_import_and_reply;
mod ingest_queue_depth;
mod mount_ingest_queue;
mod refused_ingest;
mod set_on_encoded;
#[cfg(any(test, feature = "test-seams"))]
mod arm_ingest_failure_hook;
#[cfg(feature = "test-seams")]
mod weak_ingest_queue;

#[cfg(test)]
mod tests;
