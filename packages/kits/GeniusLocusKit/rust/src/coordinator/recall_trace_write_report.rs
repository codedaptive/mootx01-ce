//! `RecallTraceWriteReport`: what one pass of the recall-trace writer did.

/// What one pass of the recall-trace writer did (`write_queued_recall_traces`,
/// and the readers' drain). Twin of Swift `RecallTraceWriteReport`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RecallTraceWriteReport {
    /// Jobs whose rows are now in `recall_trace`, written by this pass or
    /// found there already (a replay after a commit whose ack was lost).
    pub jobs_written: usize,
    /// The rows of those jobs.
    pub rows_written: usize,
    /// Jobs that could not be written and stay queued.
    pub jobs_held: usize,
    /// Insert transactions opened, batch and one-job retries alike.
    pub transactions: usize,
    /// The pass found the foreground gate held and stopped before a transaction.
    pub gave_way: bool,
    /// The pass came before the back-off's next attempt and claimed nothing.
    pub deferred: bool,
}
