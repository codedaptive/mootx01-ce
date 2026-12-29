//! `WalCheckpointMode`: which SQLite checkpoint `Storage::checkpoint_wal` runs.

/// The two checkpoint modes `Storage::checkpoint_wal` offers, SQLite's
/// `PRAGMA wal_checkpoint(PASSIVE)` and `PRAGMA wal_checkpoint(TRUNCATE)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WalCheckpointMode {
    /// Never waits (no busy handler): checkpoints as many frames as it can
    /// without blocking readers or the writer, and reports the rest as not yet
    /// checkpointed.
    Passive,
    /// Waits up to the connection's busy timeout for readers and the writer;
    /// when it gets through (`busy` false) it has checkpointed every frame and
    /// truncated the `-wal` file to 0 bytes.
    Truncate,
}
