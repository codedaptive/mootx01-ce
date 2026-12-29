import PersistenceKit

extension SQLiteBackend {
    func refuseInsideReadSnapshot(operation: String) throws {
        guard let owner = readSnapshotOwner, TransactionOwnership.owned.contains(owner) else { return }
        throw StorageError.backendError(underlying: "\(operation): refused inside a read snapshot")
    }
}
