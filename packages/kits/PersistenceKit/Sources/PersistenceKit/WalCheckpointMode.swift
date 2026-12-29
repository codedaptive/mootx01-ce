// WalCheckpointMode.swift
//
// The checkpoint modes `Storage.checkpointWAL(mode:)` offers.

/// How hard one on-demand WAL checkpoint (`Storage.checkpointWAL(mode:)`) tries.
public enum WalCheckpointMode: Sendable, Equatable, Hashable {
    /// Never waits: no busy handler runs. Checkpoints what it can without
    /// blocking readers or the writer, and reports the rest as not yet
    /// checkpointed.
    case passive

    /// Waits up to the connection's busy timeout
    /// (SQLiteConnection+BusyTimeout.swift) for readers and the writer; when
    /// it gets through (`busy` false) it has checkpointed every frame and
    /// truncated the `-wal` file to 0 bytes.
    case truncate
}
