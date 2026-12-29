#if GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG && os(macOS)

import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import MootInstallerCore
import PersistenceKitSchemaMigrations

enum FlatLayoutStep {

    typealias RelocateKey = @Sendable (URL, URL) throws -> Bool

    static func pending() -> Bool {
        FlatLayoutMigration.pending(configurationDirectory: EstateCatalog.configurationDirectory)
    }

    static func adopt(
        admission: SchemaUpgradeAdmission, now: Date,
        relocateKey: @escaping RelocateKey = { try EstateOpenPosture.relocateKey(from: $0, to: $1) }
    ) async throws {
        let configuration = EstateCatalog.configurationDirectory
        do {
            guard let record = try EstateCatalog.create().record(named: EstateCatalog.defaultName) else {
                throw UpgradeCommand.StepRefusal.defaultEstateMissing
            }
            switch try await migrate(configuration, into: record, admission: admission, now: now, relocateKey: relocateKey) {
            case .moved(.moved):
                print("  ✓ estate layout: flat estate moved from \(configuration.path) into the default estate's directory")
            case .moved(.nothingToMove):
                print("  ✓ estate layout: adopted")
            case .moved(.refused(let flat, let catalogDatabase)):
                throw UpgradeCommand.StepRefusal.flatLayoutConflict(flat: flat, catalog: catalogDatabase, reason: nil)
            case .moved(.refusedKeyConflict(let destination)):
                throw UpgradeCommand.StepRefusal.flatLayoutKeyConflict(destination: destination)
            case .reclaimed(let retired, let moved):
                print("  ✓ estate layout: the catalog estate held only the product's charter hints; retired \(retired.count) file(s) and moved \(moved.count) file(s) from \(configuration.path) into \(record.directory.path)")
            case .refused(let flat, let catalogDatabase, let reason):
                throw UpgradeCommand.StepRefusal.flatLayoutConflict(flat: flat, catalog: catalogDatabase, reason: reason)
            }
        } catch let refusal as UpgradeCommand.StepRefusal {
            print("  ✗ estate layout: \(refusal.rendered).")
            throw refusal
        } catch {
            print("  ✗ estate layout migration failed: \(error)\n    Completed moves remain in place. Run the command again to resume.")
            throw error
        }
    }

    private static func migrate(
        _ configuration: URL, into record: EstateRecord, admission: SchemaUpgradeAdmission, now: Date,
        relocateKey: @escaping RelocateKey
    ) async throws -> FlatLayoutMigration.ReclaimOutcome {
        let outcome = try FlatLayoutMigration.run(
            configurationDirectory: configuration, into: record, admission: admission, relocateKey: relocateKey)
        guard case .refused = outcome else { return .moved(outcome) }
        return try await FlatLayoutMigration.reclaimDefaultSlot(
            configurationDirectory: configuration, record: record, admission: admission,
            ownerIdentifier: MootPaths.defaultOwnerIdentifier, now: now, relocateKey: relocateKey)
    }
}

#endif
