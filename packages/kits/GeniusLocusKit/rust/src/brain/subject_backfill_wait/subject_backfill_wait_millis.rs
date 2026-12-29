// brain/subject_backfill_wait/subject_backfill_wait_millis.rs — the length of
// the subject-backfill lane's wait after an `Unavailable` answer.

/// How long the lane waits after an `Unavailable` answer, in milliseconds
/// (300 s). The same wait fact extraction gives a provider that answered
/// unavailable (`fact_extraction_workflow/fact_extraction_batch_work/run_sources.rs`,
/// `Outcome::BlockedProvider`, `next_attempt_at = epoch + 300.0`).
pub(crate) const SUBJECT_BACKFILL_WAIT_MILLIS: i64 = 300_000;
