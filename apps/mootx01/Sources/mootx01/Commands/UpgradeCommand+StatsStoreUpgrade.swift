import Foundation
import GeniusLocusKit
import MootInstallerCore
import ObserverSinkSchemaMigrations
import PersistenceKitSchemaMigrations

extension UpgradeCommand {
    static func upgradeStatsStoreStep(
        upgrade: () async throws -> (from: Int, to: Int) = {
            let result = try await ObserverSinkSchemaMigrations.upgradeStatsStore(
                at: URL(fileURLWithPath: MootPaths.daemonStatsStorePath(dataDir: EstateCatalog.configurationDirectory)),
                admission: mintSchemaUpgradeAdmission()
            )
            return (result.fromVersion, result.toVersion)
        },
        emit: (String) -> Void = { print($0) }
    ) async -> Bool {
        do {
            let (from, to) = try await upgrade()
            if from != to {
                emit("  ✓ stats store: ObserverSink \(from) → \(to)")
            }
            return true
        } catch {
            emit("  ✗ stats store: \(error)")
            return false
        }
    }
}
