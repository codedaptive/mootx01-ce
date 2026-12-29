// QueueKit crate root: module map and public re-exports.
//
// QueueKit<B>: QUEUEKIT_SPEC § 1 — facade with drain telemetry via
//   IntellectusLib. QueueLatencyWindow: rolling drain-latency percentiles.
// FilesystemBackend: QUEUEKIT_SPEC I-2, I-3, B-1 to B-7, C-7.
// PersistenceKitBackend: QUEUEKIT_SPEC I-3, B-1 to B-6 — behaviour-conformant,
//   gated on "persistencekit" feature (pulls in persistence-kit crate).
// ToolName: QUEUEKIT_INTERFACE § 2 — allowlist validation type, present in
//   both default and persistencekit builds.

pub mod error;
pub mod job;
// Reads a job file's JSON (duplicate keys, integer text, nesting);
// crate-private, used by `job::decode_job`.
mod wire_read;
// Identifier validation (SPEC § 6) shared by every backend and the drain
// lease; crate-private except for its two public bounds, re-exported below.
mod identifier;
// The stderr lines a drain writes for a job it refused (SPEC B-6, R-68).
mod refused_log;
// The per-backend completion clock (SubstrateTypes SPEC I-28, R-295).
mod completion_clock;
pub mod backend;
pub mod filesystem;
pub mod facade;
pub mod drain_lease;

#[cfg(feature = "persistencekit")]
pub mod persistencekit;

pub use error::QueueError;
pub use job::{
    ArtifactRef, CodableValue, HLC, Job, JobId, ObservationStatus, SessionId,
    SignalFile, StreamId, ToolName,
    base64url_encode, base64url_decode,
    encode_job, encode_signal, filename_for_job, sortable_hlc,
};
pub use identifier::{MAX_CLAIM_IDENTIFIER_UTF8_BYTES, MAX_STREAM_ID_UTF8_BYTES};
pub use backend::{QueueBackend, QueueClaimGate, DEFAULT_CLAIM_BATCH_LIMIT};
pub use filesystem::FilesystemBackend;
pub use facade::QueueKit;
pub use facade::QueueLatencyWindow;
pub use drain_lease::{DrainLease, DRAIN_LEASE_TTL_SECS, DRAIN_LEASE_HEARTBEAT_SECS, wall_now_secs};

#[cfg(feature = "persistencekit")]
pub use persistencekit::{
    PersistenceKitBackend, QueueKitSchema, QUEUE_KIT_TABLE_NAME,
};
#[cfg(feature = "persistencekit")]
pub mod checkpoint;
#[cfg(feature = "persistencekit")]
pub use checkpoint::{CheckpointPrecondition, QueueCheckpointLease, QueueCheckpointStore, QueueCheckpointWrite};
