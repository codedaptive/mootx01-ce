// SQLiteStorage+CheckpointWAL.swift
//
// `checkpointWAL(mode:)` on the SQLite backend (see `Storage.checkpointWAL`).
// The refusals and the PRAGMA live on the backend
// (SQLiteBackend+CheckpointWAL.swift).

import PersistenceKit

extension SQLiteStorage {

    /// One WAL checkpoint in `mode` on this storage's connection; SQLite's row
    /// as returned.
    public func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult {
        try await backend.checkpointWAL(mode: mode)
    }
}
