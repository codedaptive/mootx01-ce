// commit_chunk_sizes.rs: `COMMIT_CHUNK_ITEMS` and `COMMIT_CHUNK_ROWS`, the ingest transaction-window sizes.

// ingest_batch transaction-window sizes. The corpus shares the estate's primary
// SQLite connection (single-writer at the file level), so the per-chunk commits
// bound how long a `BEGIN IMMEDIATE` holds the write lock — long enough to
// amortise the fsync/WAL-checkpoint cost ~chunk-fold, short enough not to starve
// concurrent LocusKit captures / the governor. Items are coarser than rows
// (~providers × lanes × sub-chunks per item), so the row window is larger.
pub(super) const COMMIT_CHUNK_ITEMS: usize = 512;
pub(super) const COMMIT_CHUNK_ROWS: usize = 4096;
