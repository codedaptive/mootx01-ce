#if GLK_MIGRATION_V1_5_TO_V1_6
import CorpusKit
import Foundation
import MootProductIdentity
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import os.log

private let log = Logger(
    subsystem: MootProductIdentity.Logging.subsystem,
    category: "GeniusLocusKit"
)

package extension GeniusLocusKit {

    @discardableResult
    func runIndexCompositionColumnDropMigration(
        handle: EstateHandle,
        admission: SchemaUpgradeAdmission?,
        now: Date
    ) async throws -> IndexCompositionColumnDropMigrationReport {
        _ = try requireSchemaUpgradeAdmission(admission)
        let storage: any Storage
        do { storage = try migrationStorage(for: handle) }
        catch {
            throw IndexCompositionColumnDropMigrationError.storageUnavailable(
                reason: "no storage registered for estate: \(errorText(error))")
        }

        let declaration = CorpusIndexStateStore.schemaDeclaration
        do {
            try await migrateUnrecordedSchema(of: storage, to: declaration, heldAt: 2, admission: admission)
        } catch {
            throw IndexCompositionColumnDropMigrationError.ladderFailed(reason: errorText(error))
        }
        let version: Int
        do { version = try await storage.currentSchemaVersion(for: declaration.kitID) }
        catch {
            throw IndexCompositionColumnDropMigrationError.ladderFailed(
                reason: "checkpoint ledger read failed: \(errorText(error))")
        }

        do {
            try await EstateFormatStore(storage: storage).stamp(.v1_6, now: now)
        } catch {
            throw IndexCompositionColumnDropMigrationError.stampFailed(reason: errorText(error))
        }
        log.info("GLK 1.5→1.6 migration complete (CorpusKitIndexState v\(version, privacy: .public))")
        return IndexCompositionColumnDropMigrationReport(
            checkpointSchemaVersion: version, format: .v1_6)
    }
}
#endif
