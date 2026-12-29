import Foundation
import ObserverSink
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite

public func upgradeStatsStore(at url: URL, admission: SchemaUpgradeAdmission?) async throws -> StatsStoreUpgrade {
    guard let admission else { throw SchemaUpgradeNotAdmitted() }
    guard FileManager.default.fileExists(atPath: url.path) else {
        return StatsStoreUpgrade(fromVersion: 0, toVersion: 0)
    }
    let storage = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)
    ))
    do {
        _ = try await upgradeStorageLayout(of: storage, admission: admission)
        let stored = switch try await storage.schemaLedgerVersion(for: StatsStore.schema.kitID) {
        case .absent: 0
        case .version(let version): version
        }
        let needsUpgrade = stored > 0 && stored < StatsStore.schemaVersion
        if needsUpgrade {
            try await storage.transaction(isolation: .serializable) { tx in
                try await applyMonitoringStep(tx)
                try await migrateSchema(of: storage, to: StatsStoreLadder.declaration, admission: admission)
            }
        }
        await storage.close()
        return StatsStoreUpgrade(fromVersion: stored, toVersion: needsUpgrade ? StatsStore.schemaVersion : stored)
    } catch {
        await storage.close()
        throw error
    }
}
