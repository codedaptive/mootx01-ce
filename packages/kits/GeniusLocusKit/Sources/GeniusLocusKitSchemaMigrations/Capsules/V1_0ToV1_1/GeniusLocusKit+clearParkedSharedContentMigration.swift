#if GLK_MIGRATION_V1_0_TO_V1_1
// GeniusLocusKit+clearParkedSharedContentMigration.swift

import CorpusKit
import CorpusKitProviders
import Foundation
import MootProductIdentity
import GeniusLocusKit
import LocusKit
import OSLog
import PersistenceKit
import PersistenceKitSchemaMigrations
import SynapseKit

package extension GeniusLocusKit {
    func clearParkedSharedContentMigration(
        handle: EstateHandle, admission: SchemaUpgradeAdmission?, now: Date
    ) async throws {
        _ = try requireSchemaUpgradeAdmission(admission)
        guard let storage = try? migrationStorage(for: handle) else { return }
        try await migrateSchema(of: storage, to: SharedContentMigrationStore.schemaDeclaration, admission: admission)
        let store = SharedContentMigrationStore(storage: storage)
        guard var record = try await store.load() else { return }
        guard record.circuitBreaker?.parkedAt != nil else { return }
        record.circuitBreaker = nil
        try await store.save(record, now: now)
        migrationLog.notice(
            "shared-content migration park cleared for estate \(handle.estateUUID, privacy: .public)")
    }
}
#endif
