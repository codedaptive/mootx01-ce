// SQLiteBackend+CheckpointWAL.swift
//
// The on-demand WAL checkpoint (`Storage.checkpointWAL(mode:)`): its two
// refusals, then one `PRAGMA wal_checkpoint` on the backend's connection.

import PersistenceKit

extension SQLiteBackend {

    func checkpointWAL(mode: WalCheckpointMode) throws -> WalCheckpointResult {
        try refuseWriteBeforeActivation(operation: "checkpointWAL")
        if inTransaction || readSnapshotOwner != nil {
            throw StorageError.backendError(underlying: "checkpointWAL: a transaction is open on this storage")
        }
        let stmt = try connection.prepare("PRAGMA wal_checkpoint(\(mode == .passive ? "PASSIVE" : "TRUNCATE"))")
        defer { stmt.finalize() }
        _ = try stmt.step()
        return WalCheckpointResult(
            busy: stmt.columnInt64(0) != 0,
            log: Int(stmt.columnInt64(1)),
            checkpointed: Int(stmt.columnInt64(2)))
    }
}
