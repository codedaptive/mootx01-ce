import PersistenceKit
import PersistenceKitPostgreSQL
@preconcurrency import PostgresNIO

extension PostgreSQLBackend {
    func runStorageLayoutHop(
        _ hop: PostgreSQLLayoutHop, connection conn: PostgresConnection
    ) async throws -> StorageLayoutUpgradeReport {
        guard try await refuseNonPersistenceKitStore(connection: conn) else {
            let moved = try await hop.archiveEstateIDSchemas(conn)
            return StorageLayoutUpgradeReport(fromVersion: 0, toVersion: 0, archivedRelations: moved)
        }
        let current = StorageLayoutLedger.version
        try await ensureLayoutLedger(connection: conn)
        let stored = try await readSchemaVersion(kitID: StorageLayoutLedger.kitID, connection: conn)
        guard stored < current else {
            return StorageLayoutUpgradeReport(fromVersion: current, toVersion: current, archivedRelations: [])
        }
        try await hop.convertAudit(conn)
        try await Self.ensureAuditTable(conn, logger: logger)
        try await Self.ensureBlobTable(conn)
        let moved = try await hop.archiveEstateIDSchemas(conn)
        try await ensureRejectMutationFunction(connection: conn)
        try await stampStorageLayout(connection: conn)
        return StorageLayoutUpgradeReport(fromVersion: stored, toVersion: current, archivedRelations: moved)
    }
}
