// UpgradeCommand+runSSCFactsBackfill.swift
//
// The SSC facts backfill estate step.

import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import MootInstallerCore
import PersistenceKit
import PersistenceKitSQLite

extension UpgradeCommand {
    func runSSCFactsBackfill(estate: EstateRecord, home: URL, now: Date) async throws {
        #if os(macOS)
        let estateURL = estate.databaseURL
        guard FileManager.default.fileExists(atPath: estateURL.path) else { return }
        let encryption: EstateEncryptionConfig
        do {
            encryption = try EstateOpenPosture.resolveWithKeyOrigin(for: estate).encryption
        } catch {
            print("  ✗ ssc facts backfill failed — estate key unavailable: \(error)")
            throw error
        }
        try await Self.quiesceEstate(
            estatePIDURL: estate.pidURL,
            step: "ssc facts backfill",
            daemon: .launchd(homeDirectory: home)
        ) { () async throws -> Void in
            do {
                let configuration = EstateConfiguration(
                    estateID: UUID(),
                    backend: .sqlite(url: estateURL, busyTimeout: 5.0),
                    encryptionConfig: encryption
                )
                let storage = try SQLiteStorage(configuration: configuration)
                let owner = OwnerCredentials(ownerIdentifier: MootPaths.defaultOwnerIdentifier)
                let kit = GeniusLocusKit()
                let handle = try await kit.open(
                    storage: storage,
                    owner: owner,
                    identityKeyStore: Self.identityKeyStore(for: estate),
                    now: now
                )
                _ = try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: now)
                // The corpus must be wired for the rebuild below; the wire is
                // idempotent and does not re-stamp the manifest.
                try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)
                _ = try await SSCFactsConvergence.run(
                    ledger: Self.sscDebtLedger(for: estate),
                    payFacts: { batch in
                        try await kit.payDutyUntilSettled(.factsBackfill, in: handle, now: now,
                                                          progress: { batch($0.unitsPaid) }).unitsPaid
                    },
                    reindexKeywords: {
                        try await kit.reindexKeywords(handle: handle)
                            .map { .init(reindexed: $0.reindexed, missing: $0.missing) }
                    },
                    basisRetrainOwed: { try await kit.basisRetrainOwed(for: handle) },
                    payRetrain: { progress in
                        await kit.setRebuildProgressObserver(handle) {
                            progress(.init(phase: $0.phase.rawValue, modelID: $0.modelID, done: $0.done, total: $0.total))
                        }
                        do {
                            let report = try await kit.payDutyUntilSettled(.retrainBasis, in: handle, now: now)
                            await kit.setRebuildProgressObserver(handle, nil)
                            return report.retrainOutcome
                        } catch {
                            await kit.setRebuildProgressObserver(handle, nil)
                            throw error
                        }
                    },
                    emit: { print($0) })
                try await kit.close(handle)
                await storage.close()
                return
            } catch {
                print("""
                      ✗ ssc facts backfill failed: \(error)
                        Rows already written keep their facts. Run `mootx01 upgrade` to retry.
                    """)
                throw error
            }
        }
        #else
        return
        #endif
    }
}
