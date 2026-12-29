#if GLK_MIGRATION_V1_0_TO_V1_1

import CorpusKit
import CorpusKitProviders
import Foundation
import PersistenceKitSchemaMigrations
import MootProductIdentity
import GeniusLocusKit
import LocusKit
import OSLog
import PersistenceKit
import SynapseKit

public extension GeniusLocusKit {
    @discardableResult
    func completeSharedContentReclaim(
        handle: EstateHandle, admission: SchemaUpgradeAdmission?, now: Date
    ) async throws -> StorageMaintenanceReport? {
        _ = try requireSchemaUpgradeAdmission(admission)
        guard let storage = try? migrationStorage(for: handle) else { return nil }
        let schema = SharedContentMigrationStore.schemaDeclaration
        guard try await storage.currentSchemaVersion(for: schema.kitID) > 0 else { return nil }
        try await storage.openExisting(schema: schema)
        let store = SharedContentMigrationStore(storage: storage)
        guard var record = try await store.load(),
              record.state == .reclaimPending else { return nil }
        if record.legacyChunkCount == nil {
            record.legacyChunkCount = record.legacyChunkIDs.count
        }
        if record.legacyVectorKeyCount == nil {
            record.legacyVectorKeyCount = record.legacyVectorKeys.count
        }
        record.legacyChunkIDs = []
        record.legacyVectorKeys = []
        record.protectedBaseline = [:]
        try await store.save(record, now: now)
        var report: StorageMaintenanceReport?
        if let maintenance = storage as? any StorageMaintenance {
            _ = try await maintenance.normalizeGeometry()
            report = try await maintenance.performMaintenance()
        }
        record.reclaimedBytes = report?.reclaimedBytes ?? 0
        record.state = .complete
        try await store.save(record, now: now)
        return report
    }
}
#endif
