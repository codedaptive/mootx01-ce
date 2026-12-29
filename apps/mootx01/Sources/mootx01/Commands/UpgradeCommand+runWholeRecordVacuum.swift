// UpgradeCommand+runWholeRecordVacuum.swift
//
// The whole-record vacuum estate step and the row counts it reports.

import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import MootInstallerCore
import PersistenceKit
import PersistenceKitSQLite
import SynapseKit

extension UpgradeCommand {
    /// Vacuum the whole-record float rows (`vectors` kind 1) and the
    /// `hnsw_graph` rows nothing serves any more (GENIUSLOCUSKIT_SPEC I-26).
    /// The 1.6 to 1.7 and 1.7 to 1.8 capsules do the work inside
    /// `GLKMigrationCatalog.prepare` when the estate opens (the 1.6 to 1.7
    /// capsule also rebuilds the binary sidecar and releases the float
    /// representation claim; the 1.7 to 1.8 capsule seeds fact_extraction),
    /// so this step counts the rows before the open, opens the estate through
    /// GeniusLocusKit, counts again, and returns the freed pages to the
    /// filesystem with a VACUUM when anything was deleted. It runs BEFORE the
    /// shared-content reclaim, and before the ssc facts backfill on the
    /// estate-only route (the convergence route runs ssc facts earlier). The
    /// matrix-records step opens the estate before it and runs the whole
    /// migration chain, so this step's open runs the chain only on an estate
    /// that has not taken it yet, and leaves the estate reclaim-pending; the
    /// shared-content reclaim step that follows collects that state. Every
    /// later step finds the estate at 1.8. Idempotent: a vacuumed
    /// estate deletes nothing and skips the VACUUM.
    ///
    /// `mootx01 upgrade` is the ONLY migration vehicle.
    /// Succeeds on completion or when there is nothing to vacuum.
    func runWholeRecordVacuum(estate: EstateRecord, home: URL, now: Date) async throws {
        #if os(macOS)
        let estateURL = estate.databaseURL
        guard FileManager.default.fileExists(atPath: estateURL.path) else { return }
        let encryption: EstateEncryptionConfig
        do {
            encryption = try EstateOpenPosture.resolveWithKeyOrigin(for: estate).encryption
        } catch {
            print("  ✗ whole-record vacuum failed — estate key unavailable: \(error)")
            throw error
        }
        try await Self.quiesceEstate(
            estatePIDURL: estate.pidURL,
            step: "whole-record vacuum",
            daemon: .launchd(homeDirectory: home)
        ) { () async throws -> Void in
            do {
                let configuration = EstateConfiguration(
                    estateID: UUID(),
                    backend: .sqlite(url: estateURL, busyTimeout: 5.0),
                    encryptionConfig: encryption
                )
                let before = try await Self.wholeRecordRowCounts(configuration: configuration)
                let storage = try SQLiteStorage(configuration: configuration)
                let owner = OwnerCredentials(ownerIdentifier: MootPaths.defaultOwnerIdentifier)
                let kit = GeniusLocusKit()
                let handle = try await kit.open(
                    storage: storage,
                    owner: owner,
                    identityKeyStore: Self.identityKeyStore(for: estate),
                    now: now
                )
                // The chain runs the 1.6 to 1.7 and 1.7 to 1.8 capsules on
                // an estate that has not taken them yet; closing the estate
                // closes its connection.
                _ = try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: now)
                try await kit.close(handle)
                let after = try await Self.wholeRecordRowCounts(configuration: configuration)
                let floatRows = before.floatRows - after.floatRows
                let graphRows = before.graphRows - after.graphRows
                var reclaimedBytes: Int64 = 0
                if floatRows + graphRows > 0 {
                    let maintenance = try SQLiteStorage(configuration: configuration)
                    reclaimedBytes = try await maintenance.performMaintenance().reclaimedBytes
                    await maintenance.close()
                }
                if floatRows + graphRows == 0 {
                    print("  ✓ whole-record vacuum: nothing to reclaim")
                } else {
                    print("  ✓ whole-record vacuum: \(floatRows) float row(s), "
                        + "\(graphRows) graph row(s) deleted; "
                        + "\(reclaimedBytes) bytes returned to filesystem")
                }
                return
            } catch {
                print("""
                      ✗ whole-record vacuum failed: \(error)
                        Every serving row is untouched. Run `mootx01 upgrade` to retry.
                    """)
                throw error
            }
        }
        #else
        return
        #endif
    }

    /// The whole-record float (`vectors` kind 1) and `hnsw_graph` row counts
    /// of an estate, read through a connection of their own that is closed
    /// before the caller opens the estate. Zero when the vector tier was
    /// never registered (a Locus-only estate has no `vectors` table).
    static func wholeRecordRowCounts(
        configuration: EstateConfiguration
    ) async throws -> (floatRows: Int, graphRows: Int) {
        let storage = try SQLiteStorage(configuration: configuration)
        do {
            guard try await storage.currentSchemaVersion(for: VectorStore.kitID) > 0 else {
                await storage.close()
                return (0, 0)
            }
            let floatRows = try await storage.rowStore.count(
                table: "vectors",
                where: .eq(Column(table: "vectors", name: "kind"),
                           .int(Int64(VectorKind.float32.rawValue))))
            let graphRows = try await storage.rowStore.count(table: "hnsw_graph", where: nil)
            await storage.close()
            return (floatRows, graphRows)
        } catch {
            await storage.close()
            throw error
        }
    }
}
