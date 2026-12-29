import PersistenceKit

extension SQLiteBackend {
    func refuseWriteBeforeActivation(operation: String) throws {
        try refuseInsideReadSnapshot(operation: operation)
        switch openPhase {
        case .ordinary, .activated:
            try retryPendingSynchronousRestore(operation: operation)
        case .admitted:
            throw StorageError.backendError(
                underlying: "admitted storage is not activated; call activate() before \(operation)")
        case .frozenActivated:
            throw StorageError.backendError(underlying: "frozen storage refuses writes; \(operation) refused")
        }
    }

    func refuseTransactionBeforeActivation(operation: String) throws {
        if openPhase == .frozenActivated {
            try refuseInsideReadSnapshot(operation: operation)
        } else {
            try refuseWriteBeforeActivation(operation: operation)
        }
    }
}
