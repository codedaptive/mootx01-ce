// ingest_max_attempts.rs: `INGEST_MAX_ATTEMPTS`, the at-least-once retry budget of one ingest.

/// The bounded at-least-once retry budget for a single ingest. Corpus ingest is
/// idempotent (content-addressed chunk ids), so in-place retry is the
/// spec-sanctioned consumer-retry pattern (QueueKit B-7 forbids the QUEUE
/// auto-requeuing, not the CONSUMER retrying an idempotent op).
pub(super) const INGEST_MAX_ATTEMPTS: usize = 8;
