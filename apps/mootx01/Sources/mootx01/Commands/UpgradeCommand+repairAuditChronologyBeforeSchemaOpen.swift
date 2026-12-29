import Foundation
import PersistenceKitSQLite
import PersistenceKitSchemaMigrations

extension UpgradeCommand {
    static func repairAuditChronologyBeforeSchemaOpen(
        storage: SQLiteStorage, admission: SchemaUpgradeAdmission, now: Date
    ) async throws -> AuditChronologyRepairReport? {
        if try await storage.hasNoTables() { return nil }
        return try await repairAuditChronology(of: storage, admission: admission, now: now)
    }
}
