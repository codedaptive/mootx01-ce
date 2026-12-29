//! The auto-checkpoint threshold inside a bulk-write bracket.

/// The automatic-checkpoint threshold, in WAL pages, of a bulk-write bracket opened with no
/// deferred-checkpoint bracket around it: about 128 MB at 4 KB pages. A bulk pass commits many
/// large transactions; at the default 1000 each would pay a checkpoint, and with no checkpoint
/// until the end the log would hold the whole pass (a basis retrain's re-embed writes about 10 KB
/// of WAL per drawer: 1 GB at 100,000 drawers, tens of GB at a million). At this bound SQLite
/// checkpoints once per 128 MB and the next write restarts the log, so the file stays within the
/// bound plus one transaction.
pub const BULK_WRITE_WAL_PAGES: i64 = 32_768;
