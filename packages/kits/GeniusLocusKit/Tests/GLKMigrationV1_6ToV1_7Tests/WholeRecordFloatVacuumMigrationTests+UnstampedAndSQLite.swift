#if GLK_MIGRATION_V1_6_TO_V1_7

import CorpusKit
import EngramLib
import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitInMemory
import PersistenceKitSQLite
@testable import SynapseKit
import Testing
@testable import GeniusLocusKitSchemaMigrations

@testable import GeniusLocusKit

// WholeRecordFloatVacuumMigrationTests: the unstamped refusal, the SQLite sidecar rewritten and loaded
// without a rebuild, and the chain from v1_5.

extension WholeRecordFloatVacuumMigrationTests {

    // MARK: §4 Unstamped estate (nil stamp): refused, never stamped (S-195, S-213)

    @Test
    func unstampedEstateIsRefusedWithoutRunningTheCapsule() async throws {
        let storage = inMemory()
        _ = try await LocusKit.Estate.create(storage: storage, owner: testOwner, now: testNow)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(
            storage: storage, owner: testOwner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: testNow)
        await #expect(throws: GLKMigrationCatalogError.migrationRequired(cause: .unstamped)) {
            try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: testNow)
        }
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == nil)
        // The capsule never ran: no SynapseKit ledger row was created by it.
        #expect(try await storage.currentSchemaVersion(for: VectorStore.kitID) == 0)
    }

    // MARK: §5 SQLite: the sidecar is rewritten and a fresh store loads it as current

    @Test
    func sqliteEstateSidecarIsRebuiltAndLoadsWithoutARebuild() async throws {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("glk-mig17-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        // Removed on every exit, pass or throw, with everything the estate
        // wrote inside it.
        defer { try? FileManager.default.removeItem(at: dir) }
        let url = dir.appendingPathComponent("estate.sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        let (kit, handle) = try await makeEstate(storage: storage, stampedAt: .v1_6)
        let before = try await orderedIDs(storage)
        let sidecar = try #require(VectorStore.defaultSidecarURL(for: storage))

        let report = try await kit.runWholeRecordFloatVacuumMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: testNow)
        #expect(report.floatRows == 2 && report.graphRows == 1 && report.claimsReleased == 1)
        #expect(FileManager.default.fileExists(atPath: sidecar.path), "the capsule rewrites the binary sidecar")

        // A fresh store over the vacuumed table finds the sidecar current: no
        // stale-sidecar rebuild, and the binary lane serves the same order.
        let fresh = VectorStore(storage: storage, sidecarURL: sidecar)
        let after = try await fresh.findNearest(probe: probe, modelID: model, limit: 10).map(\.itemID)
        #expect(after == before)
        #expect(await fresh.sidecarRebuildCount == 0, "the sidecar the capsule wrote is current")
        #expect(try await kindCount(storage, 1) == 0)
        // The 1.6→1.7 capsule stamps .v1_7; this pins the capsule's own output,
        // not the chain's final stamp (which would be .current after all capsules run).
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_7)
        try await kit.close(handle)
        await storage.close()
    }

    // MARK: §6 Chain from v1_5 ends at current

    #if GLK_MIGRATION_V1_5_TO_V1_6
    @Test
    func v1_5EstateRunsBothCapsulesToCurrent() async throws {
        let storage = inMemory()
        let (kit, handle) = try await makeEstate(storage: storage, stampedAt: .v1_5)
        let prep = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: testNow)
        #expect(prep.format == .current)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .current)
        #expect(try await kindCount(storage, 1) == 0)
        #expect(try await graphCount(storage) == 0)
        #expect(try await kindCount(storage, 0) == 2)
        #expect(try await kindCount(storage, 2) == 2)
    }
    #endif

}

#endif // GLK_MIGRATION_V1_6_TO_V1_7
