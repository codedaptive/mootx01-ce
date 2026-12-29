// QueueError per QUEUEKIT_SPEC § 6 (error model) and QUEUEKIT_INTERFACE § 4.
//
// Text associated values carry String (not typed wrappers) because QueueError is
// returned across the QueueBackend trait boundary, where type-erased error
// context is most useful.

use std::fmt;

#[derive(Debug)]
pub enum QueueError {
    DirectoryCreationFailed(String),
    WriteFailed(String),
    RenameFailed { from: String, to: String, msg: String },
    DecodingFailed(String),
    /// A tool name was not found in the allowlist; carries the raw name.
    UnknownTool(String),
    JobNotFound(String),
    WatcherFailed(String),
    /// A tmp/ file is older than the stale-sweep threshold.
    /// `age_secs` is the file age in seconds.
    StaleTmpFile { path: String, age_secs: f64 },
    BackendUnavailable(String),
    InvalidTerminalStatus(String),
    /// `await_drain(...)` exceeded its timeout with work still on either
    /// frontier. The timeout is decided on the outstanding count; the depths
    /// carried here are two fresh reads taken when the timeout fires, pending
    /// first, then in-flight. If either read fails, that backend error is
    /// returned instead of this variant. A caller can log how far the queue
    /// was from empty when it gave up (a non-zero `in_flight` points at a
    /// stalled drain worker; a non-zero `pending` at a worker that never
    /// claimed).
    DrainTimeout { pending: usize, in_flight: usize },
    /// A stream_id, job id, or other caller-supplied identifier contains a
    /// path separator (`/` or `\`), equals `.` or `..`, or contains an ASCII
    /// control character. Such identifiers can escape the queue root when used
    /// as filename components. Also, at write, a stream id and job id together
    /// longer than `MAX_CLAIM_IDENTIFIER_UTF8_BYTES` UTF-8 bytes, or, at
    /// `acquire_drain_lease`, a stream id longer than
    /// `MAX_STREAM_ID_UTF8_BYTES`: its names could exceed NAME_MAX.
    InvalidIdentifier(String),
    /// The completion stamp has no representable successor: the generator's
    /// last stamp is `(i64::MAX, i32::MAX)` (R-295). Returned by
    /// `FilesystemBackend`'s `complete` and `complete_batch` before anything
    /// is written for that job. Permanent for that generator. Swift parity:
    /// `QueueError.counterExhausted`.
    CounterExhausted,
}

impl fmt::Display for QueueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl std::error::Error for QueueError {}

impl From<std::io::Error> for QueueError {
    fn from(e: std::io::Error) -> Self {
        QueueError::WriteFailed(e.to_string())
    }
}

impl From<serde_json::Error> for QueueError {
    fn from(e: serde_json::Error) -> Self {
        QueueError::DecodingFailed(e.to_string())
    }
}
