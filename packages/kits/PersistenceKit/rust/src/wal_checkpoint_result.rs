//! `WalCheckpointResult`: the row `Storage::checkpoint_wal` returns.

/// SQLite's three `PRAGMA wal_checkpoint` columns, as SQLite returns them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WalCheckpointResult {
    /// The checkpoint could not finish because a reader or the writer held
    /// frames it needed (SQLite's first column is 1).
    pub busy: bool,
    /// Frames in the WAL; -1 when the database is not in WAL mode.
    pub log: i64,
    /// Frames moved back into the database file; -1 when the database is not
    /// in WAL mode.
    pub checkpointed: i64,
}

impl WalCheckpointResult {
    /// The answer of a database, or a backend, with no write-ahead log:
    /// SQLite's not-in-WAL-mode row (busy 0, log -1, checkpointed -1).
    pub const NO_WAL: Self = Self { busy: false, log: -1, checkpointed: -1 };
}
