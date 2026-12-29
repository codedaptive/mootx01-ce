// WalCheckpointResult.swift
//
// The answer of `Storage.checkpointWAL(mode:)`: SQLite's three
// `PRAGMA wal_checkpoint` columns, in order.

/// One WAL checkpoint's outcome, as SQLite's `PRAGMA wal_checkpoint` returns it.
public struct WalCheckpointResult: Sendable, Equatable {
    /// The checkpoint could not finish because a reader or the writer was in
    /// the way.
    public let busy: Bool
    /// Frames in the WAL; -1 when the database is not in WAL mode.
    public let log: Int
    /// Frames moved back into the database; -1 when the database is not in
    /// WAL mode.
    public let checkpointed: Int

    public init(busy: Bool, log: Int, checkpointed: Int) {
        self.busy = busy
        self.log = log
        self.checkpointed = checkpointed
    }

    /// The answer when there is no write-ahead log: SQLite's -1/-1 row for a
    /// database not in WAL mode, and the default for backends with none.
    public static let noWAL = WalCheckpointResult(busy: false, log: -1, checkpointed: -1)
}
