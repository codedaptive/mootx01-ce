import PersistenceKit
import PersistenceKitSchemaMigrations

extension GLKMigrationCatalog {
    public static func vacuumIfPending(storage: any Storage, admission: SchemaUpgradeAdmission?) async throws -> Bool {
        _ = try requireSchemaUpgradeAdmission(admission)
        let schema = GLKUpgradePending.schema
        guard try await storage.currentSchemaVersion(for: schema.kitID) > 0 else { return false }
        try await storage.openExisting(schema: schema)
        let table = GLKUpgradePending.table
        guard try await storage.rowStore.count(table: table, where: nil) > 0 else { return false }
        guard let maintenance = storage as? any StorageMaintenance else {
            throw StorageError.featureGated(feature: "maintenance")
        }
        _ = try await maintenance.performMaintenance()
        _ = try await storage.rowStore.delete(table: table, where: .isTrue)
        return true
    }
}
