//! The WAL auto-checkpoint threshold and the journal size limit.

/// SQLite's default automatic-checkpoint threshold, in WAL pages: the value
/// restored when a bulk-write bracket ends.
pub(super) const WAL_AUTOCHECKPOINT_PAGES: i64 = 1000;

/// 64 MiB: the size SQLite truncates the WAL file back to when the first write after a checkpoint
/// restarts the log and commits (a transaction larger than the limit keeps its own size). The
/// automatic checkpoint is passive and never shrinks the file, so without a
/// limit the file stays at its high-water size (4.5 GB measured after a burst). 64 MiB is 16x the
/// resting log (1000 pages, about 4 MB at 4 KB pages), so an ordinary checkpoint cycle never
/// truncates and regrows the file. The trade-off: up to 64 MiB of disk stays held by an idle log,
/// and a bulk pass at its `BULK_WRITE_WAL_PAGES` bound (about 128 MB) is cut back to 64 MiB at
/// each restart. The Swift twin is `SQLiteConnection.journalSizeLimitBytes`, with the same value.
pub(super) const JOURNAL_SIZE_LIMIT_BYTES: i64 = 67_108_864;
