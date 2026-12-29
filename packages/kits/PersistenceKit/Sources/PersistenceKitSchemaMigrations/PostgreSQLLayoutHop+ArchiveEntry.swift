import PersistenceKitPostgreSQL
import PersistenceKit
@preconcurrency import PostgresNIO

extension PostgreSQLLayoutHop {
    private static func archiveFailure(_ error: Error) -> StorageError {
        if let storageError = error as? StorageError, case let .backendError(underlying) = storageError {
            return .backendError(underlying: "archive: \(underlying)")
        }
        return .backendError(underlying: "archive: \(error)")
    }

    func archiveEstateIDSchemas(_ conn: PostgresConnection) async throws -> [ArchivedRelation] {
        do {
            return try await archiveInTransaction(conn)
        } catch {
            throw Self.archiveFailure(error)
        }
    }
}
