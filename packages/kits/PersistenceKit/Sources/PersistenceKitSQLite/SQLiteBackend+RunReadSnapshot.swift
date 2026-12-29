import Foundation
import PersistenceKit

extension SQLiteBackend {
    func runReadSnapshot<T: Sendable>(
        _ block: (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try refuseNestedTransaction(operation: "readSnapshot")
        try await acquireGate()
        do {
            try connection.exec("BEGIN DEFERRED")
        } catch {
            releaseGate()
            throw error
        }
        do {
            let statement = try connection.prepare("PRAGMA schema_version")
            defer { statement.finalize() }
            _ = try statement.step()
        } catch {
            try? connection.exec("ROLLBACK")
            releaseGate()
            throw error
        }
        let owner = UUID()
        transactionOwner = owner
        readSnapshotOwner = owner
        let txn = SQLiteTransaction(backend: self)
        let scope = TransactionScope(backend: ObjectIdentifier(self))
        defer { scope.close() }
        do {
            let result = try await Self.$currentScope.withValue(scope) {
                try await TransactionOwnership.$owned.withValue(TransactionOwnership.owned + [owner]) {
                    try await block(txn)
                }
            }
            try connection.exec("COMMIT")
            endReadSnapshot()
            return result
        } catch {
            try? connection.exec("ROLLBACK")
            endReadSnapshot()
            throw error
        }
    }

    private func endReadSnapshot() {
        readSnapshotOwner = nil
        releaseTransactionOwner()
        releaseGate()
    }
}
