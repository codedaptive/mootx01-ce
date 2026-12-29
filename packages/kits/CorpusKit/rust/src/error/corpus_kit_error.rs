// corpus_kit_error.rs: `CorpusKitError` and its impls.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CorpusKitError {
    EncodingFailure(String),
    DecodingFailure(String),
    TokenizerUnavailable(String),
    ModelUnavailable(String),
    EmbeddingFailed(String),
    StoreUnavailable(String),
    MigrationRequired { stored: i32, required: i32 },
    /// The encode stream made no observable progress within the wait window.
    /// The store is busy, not unavailable; the progress counter is per process.
    DrainTimeout { pending: usize, in_flight: usize },
    NotTrainable(String),
    /// An attached-mode Corpus was asked to do something only standalone mode
    /// permits: mutate canonical content through CorpusKit, or configure passage
    /// indexing. Rejected before anything is written.
    AttachedModeViolation(String),
    /// A (mode, index-unit) or store configuration is structurally invalid.
    InvalidConfiguration(String),
    /// A queued job's (revision, digest) no longer matches the current canonical
    /// record. The job is stale: it is rejected without advancing the index checkpoint.
    StaleRevision(String),
    /// An HLC clock has no successor stamp: the chunk clock's next stamp needs physical
    /// time past `i64::MAX`, or a generator (the chunk clock or the queue
    /// clock) is at `(i64::MAX, i32::MAX)`. The clock is left
    /// unchanged. Permanent for the chunk clock and the queue clock (one generator per
    /// Storage instance); the latch passes it up; its fresh generator's first send cannot raise it.
    CounterExhausted,
    /// The shared ingest-accounting authority requires held maintenance before work can proceed.
    IngestAccountingMaintenanceRequired,
    RetrainingSkipped(crate::RetrainingSkipReason),
}

impl std::fmt::Display for CorpusKitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CorpusKitError::EncodingFailure(s) => write!(f, "encoding failure: {}", s),
            CorpusKitError::DecodingFailure(s) => write!(f, "decoding failure: {}", s),
            CorpusKitError::TokenizerUnavailable(s) => write!(f, "tokenizer unavailable: {}", s),
            CorpusKitError::ModelUnavailable(s) => write!(f, "model unavailable: {}", s),
            CorpusKitError::EmbeddingFailed(s) => write!(f, "embedding failed: {}", s),
            CorpusKitError::MigrationRequired { stored, required } => write!(
                f,
                "CorpusKit store is at schema version {stored}, below the required {required}; run mootx01 upgrade"
            ),
            CorpusKitError::StoreUnavailable(s) => write!(f, "store unavailable: {}", s),
            CorpusKitError::DrainTimeout { pending, in_flight } => write!(
                f,
                "encode drain made no progress: {pending} pending, {in_flight} in flight"
            ),
            CorpusKitError::NotTrainable(s) => write!(f, "not trainable: {}", s),
            CorpusKitError::AttachedModeViolation(s) => {
                write!(f, "attached-mode violation: {}", s)
            }
            CorpusKitError::InvalidConfiguration(s) => {
                write!(f, "invalid configuration: {}", s)
            }
            CorpusKitError::StaleRevision(s) => write!(f, "stale revision: {}", s),
            CorpusKitError::CounterExhausted => write!(f, "HLC counter exhausted"),
            CorpusKitError::IngestAccountingMaintenanceRequired => {
                write!(f, "ingest accounting maintenance required")
            }
            CorpusKitError::RetrainingSkipped(reason) => write!(f, "retraining skipped: {:?}", reason),
        }
    }
}

impl CorpusKitError {
    /// True when this error is SQLite telling the caller the file is
    /// momentarily held by another connection (SQLITE_BUSY, or SQLITE_LOCKED
    /// from a checkpointer / shared-cache holder) rather than reporting
    /// anything wrong with the work itself. Such an error clears on its own,
    /// so a queued job that met one is retried later instead of failed.
    ///
    /// The error type carries no SQLite result code: every store failure is
    /// flattened into `StoreUnavailable(String)` at the storage boundary, so
    /// the only signal left is the text. The Debug form of a rusqlite failure
    /// names the code (`DatabaseBusy`, `DatabaseLocked`) and the Display form
    /// is SQLite's own message ("database is locked" for BUSY, "database
    /// table is locked" for LOCKED); either spelling matches. A site may carry
    /// the Display text alone or `<op>: <Debug of the StorageError>`, where the
    /// busy text sits inside the variant's string field; the search finds it in both.
    pub fn is_store_busy(&self) -> bool {
        match self {
            CorpusKitError::StoreUnavailable(text) => {
                text.contains("DatabaseBusy")
                    || text.contains("DatabaseLocked")
                    || text.contains("database is locked")
                    || text.contains("database table is locked")
            }
            _ => false,
        }
    }
}

impl CorpusKitError {
    /// True when retrying the same work cannot succeed, so a queued job that met
    /// this error is replied Blocked at once and recorded instead of retried.
    /// Only `CounterExhausted` is permanent: every other error is either busy
    /// (retried later) or reported by the attempt that raised it.
    pub fn is_permanent_refusal(&self) -> bool {
        matches!(self, CorpusKitError::CounterExhausted)
    }
}

impl std::error::Error for CorpusKitError {}
