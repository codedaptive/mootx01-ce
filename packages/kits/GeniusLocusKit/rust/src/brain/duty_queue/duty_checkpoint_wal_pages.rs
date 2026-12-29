// brain/duty_queue/duty_checkpoint_wal_pages.rs — the WAL bound a duty's
// writes are deferred to.

/// WAL pages a duty's writes may leave in the estate and queue files before SQLite checkpoints
/// them (about 128 MB at 4 KB pages). At the default 1000 a drain batch on a large estate crosses
/// the threshold in nearly every commit, since each commit dirties hundreds of scattered B-tree
/// pages, so each commit would pay a checkpoint that copies those pages into a large file and
/// fsyncs it. Deferred to this bound, one checkpoint folds many batches' commits, and a page
/// several of them rewrote (lane rows, index interiors, queue pages) is copied once.
pub const DUTY_CHECKPOINT_WAL_PAGES: i64 = 32_768;
