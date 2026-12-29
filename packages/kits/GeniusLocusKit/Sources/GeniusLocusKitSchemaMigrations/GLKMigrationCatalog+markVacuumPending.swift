import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations

extension GLKMigrationCatalog {
    public static func markVacuumPending(
        storage: any Storage, admission: SchemaUpgradeAdmission?, step: String, now: Date
    ) async throws {
        _ = try requireSchemaUpgradeAdmission(admission)
        try await GLKUpgradePending.record(storage: storage, admission: admission, step: step, now: now)
    }
}
