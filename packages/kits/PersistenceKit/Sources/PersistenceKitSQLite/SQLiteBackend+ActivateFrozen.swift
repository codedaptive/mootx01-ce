import PersistenceKit

extension SQLiteBackend {
    func activateFrozen() throws {
        switch openPhase {
        case .frozenActivated:
            return
        case .ordinary, .activated:
            throw StorageError.backendError(
                underlying: "activateFrozen() needs an admitted storage; this storage is already writable")
        case .admitted:
            try refuseInsideReadSnapshot(operation: "activateFrozen()")
            guard !inTransaction, readSnapshotOwner == nil else {
                throw StorageError.backendError(underlying: "activateFrozen() cannot run inside a transaction block")
            }
            try connection.applyConnectionPragmas()
            openPhase = .frozenActivated
        }
    }
}
