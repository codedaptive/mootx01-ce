import ConvergenceKitSchemaMigrations
import CorpusKitProviders
import CorpusKitSchemaMigrations
import Foundation
import GeniusLocusKit
import PersistenceKitSchemaMigrations
import QueueKit

extension GLKMigrationCatalog {
    /// Upgrades an admitted estate to the current format, queueing the corpus rebuilds it owes on `queue`.
    public static func continueUpgrade(
        _ admitted: GLKAdmittedEstate,
        kit: GeniusLocusKit,
        handle: EstateHandle,
        admission: SchemaUpgradeAdmission?,
        queue: QueueKit,
        now: Date
    ) async throws -> GLKMigrationPreparation {
        let token = try requireSchemaUpgradeAdmission(admission)
        let storage = try await kit.migrationStorage(for: handle)
        var adoptsMatrixRecords = false
        if admitted.format >= .v1_10 {
            adoptsMatrixRecords = try await validateUnrecordedMatrixRecords(on: storage)
        }
        _ = try await GeometryNormalizationCapsule.run(storage: storage, admission: token)
        var preparation = GLKMigrationPreparation(format: .current, migrated: false, migrationState: nil)
        if case .historical(let found) = admitted.admission {
            preparation = try await runCompiledChain(
                kit: kit, handle: handle, from: found, admission: token, now: now)
        }
        try await upgradeComponents(on: storage, admission: token, adoptsMatrixRecords: adoptsMatrixRecords)
        try await upgradeCorpusSchema(
            storage: storage, admission: token, queue: queue, models: CorpusEnsemble.defaultEnsemble(), now: now)
        _ = try await upgradeConvergenceKitSchema(storage: storage, admission: token)
        if case .historical = admitted.admission {
            _ = try await kit.rebuildPendingRoots(handle, now: now, shouldContinue: { true })
        }
        return preparation
    }
}
