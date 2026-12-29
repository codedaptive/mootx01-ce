#if GLK_MIGRATION_V1_6_TO_V1_7
import CorpusKit
import Foundation
import MootProductIdentity
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import SynapseKit
import os.log

private let log = Logger(
    subsystem: MootProductIdentity.Logging.subsystem,
    category: "GeniusLocusKit"
)

package extension GeniusLocusKit {

    @discardableResult
    func runWholeRecordFloatVacuumMigration(
        handle: EstateHandle,
        admission: SchemaUpgradeAdmission?,
        now: Date
    ) async throws -> WholeRecordFloatVacuumMigrationReport {
        _ = try requireSchemaUpgradeAdmission(admission)
        let storage: any Storage
        do { storage = try migrationStorage(for: handle) }
        catch {
            throw WholeRecordFloatVacuumMigrationError.storageUnavailable(
                reason: "no storage registered for estate: \(errorText(error))")
        }

        if let provisioned = try? await provisionedEmbeddingProvider(for: handle),
           !provisioned.isEmpty, provisioned != Self.encoderProviderID {
            do {
                try await EstateFormatStore(storage: storage).stamp(.v1_7, now: now)
            } catch {
                throw WholeRecordFloatVacuumMigrationError.stampFailed(reason: errorText(error))
            }
            log.info("GLK 1.6→1.7 migration: whole-record provider \(provisioned, privacy: .public) named in the manifest; float rows kept")
            return WholeRecordFloatVacuumMigrationReport(
                floatRows: 0, graphRows: 0, claimsReleased: 0, vacuumed: false, format: .v1_7)
        }

        guard let sharedStorage = storage as? any Storage & AnyObject else {
            throw WholeRecordFloatVacuumMigrationError.vacuumFailed(
                reason: "estate storage is not a class instance; it has no shared VectorStore")
        }
        let floatRows: Int
        let graphRows: Int
        do {
            try await VectorStore.prepareSchemaLedger(storage: storage)
            try await migrateSchema(of: storage, to: VectorStore.schemaDeclaration, admission: admission)
            try await VectorRepresentationClaims.prepareSchemaLedger(storage: storage)
            try await migrateSchema(of: storage, to: VectorRepresentationClaims.schemaDeclaration, admission: admission)
            let vectors = try VectorStore.shared(
                for: sharedStorage, sidecarURL: VectorStore.defaultSidecarURL(for: storage))
            try await GLKUpgradePending.record(
                storage: storage, admission: admission, step: "whole-record-vacuum", now: now)
            (floatRows, graphRows) = try await vectors.reclaimWholeRecordFloatRows()
        } catch {
            throw WholeRecordFloatVacuumMigrationError.vacuumFailed(reason: "\(error)")
        }

        var claimsReleased = 0
        do {
            let claims = VectorRepresentationClaims(storage: storage)
            for key in try await claims.claims(consumer: CorpusContentEngine.claimsConsumer)
            where key.vectorIndex == 1 {
                try await claims.releaseClaim(consumer: CorpusContentEngine.claimsConsumer, key: key)
                claimsReleased += 1
            }
        } catch {
            throw WholeRecordFloatVacuumMigrationError.claimReleaseFailed(reason: errorText(error))
        }

        do {
            try await EstateFormatStore(storage: storage).stamp(.v1_7, now: now)
        } catch {
            throw WholeRecordFloatVacuumMigrationError.stampFailed(reason: errorText(error))
        }
        log.info("GLK 1.6→1.7 migration complete (\(floatRows, privacy: .public) float rows, \(graphRows, privacy: .public) graph rows, \(claimsReleased, privacy: .public) claims released)")
        return WholeRecordFloatVacuumMigrationReport(
            floatRows: floatRows, graphRows: graphRows, claimsReleased: claimsReleased,
            vacuumed: true, format: .v1_7)
    }
}
#endif
