import PersistenceKit
import PersistenceKitSQLite

extension SQLiteStorage {
    func runStorageLayoutHop() async throws -> StorageLayoutUpgradeReport {
        try await layoutWrite { backend in
            guard try backend.refuseNonPersistenceKitStore() else {
                return StorageLayoutUpgradeReport(fromVersion: 0, toVersion: 0, archivedRelations: [])
            }
            let current = StorageLayoutLedger.version
            let stored = try backend.currentSchemaVersion(kitID: StorageLayoutLedger.kitID)
            guard stored < current else {
                return StorageLayoutUpgradeReport(fromVersion: current, toVersion: current, archivedRelations: [])
            }
            try backend.connection.exec(SQLiteSchema.migrationsTableSQL)
            try backend.connection.exec(SQLiteSchema.blobTableSQL)
            try backend.convertLongNameAuditTable()
            try backend.connection.exec(SQLiteSchema.auditTableSQL)
            try backend.addAuditReasonIfAbsent()
            try backend.addAuditHLCColumnsAndBackfill()
            try backend.dropPackedAuditIndexes()
            try backend.createAuditChronoIndexes()
            try backend.stampStorageLayout()
            return StorageLayoutUpgradeReport(fromVersion: stored, toVersion: current, archivedRelations: [])
        }
    }
}
