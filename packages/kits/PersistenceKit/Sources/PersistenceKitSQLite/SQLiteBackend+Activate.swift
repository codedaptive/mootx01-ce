// SQLiteBackend+Activate.swift
//
// The backend side of `SQLiteStorage.activate()`.

import PersistenceKit

extension SQLiteBackend {

    /// See `SQLiteStorage.activate()`.
    func activate() throws {
        switch openPhase {
        case .ordinary, .activated:
            return
        case .frozenActivated:
            throw StorageError.backendError(underlying: "activate() cannot run on a frozen storage; it stays read-only")
        case .admitted:
            try refuseInsideReadSnapshot(operation: "activate()")
            guard !inTransaction, readSnapshotOwner == nil else {
                throw StorageError.backendError(underlying: "activate() cannot run inside a transaction block")
            }
            do {
                try connection.runDeferredSetup()
            } catch {
                try? connection.exec("PRAGMA query_only = 1;")
                try? connection.setNoCheckpointOnClose(true)
                throw error
            }
            openPhase = .activated
        }
    }
}
