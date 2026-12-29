import Foundation
import GeniusLocusKit
import PersistenceKitSchemaMigrations
import QueueKit

extension GLKMigrationCatalog {
    /// Upgrades the estate behind `handle`, storage layout first, queueing the corpus rebuilds it owes on `queue`.
    public static func upgrade(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        admission: SchemaUpgradeAdmission?,
        queue: QueueKit,
        now: Date
    ) async throws -> GLKMigrationPreparation {
        let token = try requireSchemaUpgradeAdmission(admission)
        let admitted = try await upgradeStorage(kit.migrationStorage(for: handle), admission: token)
        return try await continueUpgrade(
            admitted, kit: kit, handle: handle, admission: token, queue: queue, now: now)
    }
}
