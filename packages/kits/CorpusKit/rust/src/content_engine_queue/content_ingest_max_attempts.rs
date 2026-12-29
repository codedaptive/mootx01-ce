// content_ingest_max_attempts.rs: `CONTENT_INGEST_MAX_ATTEMPTS`, the retry budget
// of a content index job.

/// Retry budget for a content index job that fails for a reason other than a
/// busy store. A busy store never spends this budget (see
/// `CorpusKitError::is_store_busy`).
pub const CONTENT_INGEST_MAX_ATTEMPTS: usize = 3;
