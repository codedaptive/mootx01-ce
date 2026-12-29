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

// WholeRecordFloatVacuumMigrationTests: a whole-record provider keeping its rows, the span encoder still
// vacuuming, the v1_7 guard skipping the capsule, and the capsule using the storage's shared store.

extension WholeRecordFloatVacuumMigrationTests {

    // MARK: §7 The audition build keeps a whole-record provider's rows

    @Test
    func wholeRecordProviderInTheManifestKeepsTheRows() async throws {
        let storage = inMemory()
        let (kit, handle) = try await makeEstate(storage: storage, stampedAt: .v1_6)
        try await kit.provisionEmbeddingProvider("apple-nl-v1", for: handle)
        let report = try await kit.runWholeRecordFloatVacuumMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: testNow)
        #expect(report == WholeRecordFloatVacuumMigrationReport(
            floatRows: 0, graphRows: 0, claimsReleased: 0, vacuumed: false, format: .v1_7))
        #expect(try await kindCount(storage, 1) == 2)
        #expect(try await graphCount(storage) == 1)
        #expect(try await claimLanes(storage) == [0, 1])
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_7)
    }

    @Test
    func spanEncoderInTheManifestStillVacuums() async throws {
        let storage = inMemory()
        let (kit, handle) = try await makeEstate(storage: storage, stampedAt: .v1_6)
        try await kit.provisionEmbeddingProvider(GeniusLocusKit.encoderProviderID, for: handle)
        let report = try await kit.runWholeRecordFloatVacuumMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: testNow)
        #expect(report.vacuumed)
        #expect(try await kindCount(storage, 1) == 0)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_7)
    }

    // MARK: §8 Chain from v1_7 skips this capsule: the rows survive

    /// The catalog runs this capsule only when `found < .v1_7`. An estate
    /// stamped exactly v1_7 carries the rows the capsule would delete, so
    /// their survival is what shows the guard skipped it: without the guard
    /// the kind 1 count drops to 0, the graph row goes and the lane-1 claim
    /// is released, and each of those assertions goes red.
    @Test
    func v1_7EstateKeepsTheRowsBecauseTheChainSkipsTheCapsule() async throws {
        let storage = inMemory()
        let (kit, handle) = try await makeEstate(storage: storage, stampedAt: .v1_7)
        let before = try await orderedIDs(storage)
        let prep = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: testNow)
        #expect(prep.format == .current)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .current)
        #expect(try await kindCount(storage, 1) == 2, "the guard kept the float rows")
        #expect(try await graphCount(storage) == 1, "the guard kept the graph row")
        #expect(try await claimLanes(storage) == [0, 1], "the guard kept the lane-1 claim")
        #expect(try await kindCount(storage, 0) == 2)
        #expect(try await kindCount(storage, 2) == 2)
        #expect(try await orderedIDs(storage) == before)
    }

    // MARK: §9 The capsule runs on the storage's one shared VectorStore

    /// The capsule takes its store with `VectorStore.shared(for:sidecarURL:)`
    /// on the storage the coordinator holds for the estate (SYNAPSEKIT_SPEC
    /// § 11). A live store on that storage opened with a different sidecar
    /// makes the lookup refuse, so the capsule fails `vacuumFailed` and no row
    /// goes; a store constructed directly would not see the held one and the
    /// vacuum would run. With the matching sidecar (none, in memory) the held
    /// store is the one the capsule used: the lookup afterwards returns that
    /// same instance.
    @Test
    func capsuleUsesTheStoragesSharedVectorStore() async throws {
        let storage = inMemory()
        let (kit, handle) = try await makeEstate(storage: storage, stampedAt: .v1_6)

        let otherSidecar = FileManager.default.temporaryDirectory
            .appendingPathComponent("glk-mig17-other-\(UUID().uuidString).vec")
        do {
            let mismatched = try VectorStore.shared(for: storage, sidecarURL: otherSidecar)
            do {
                _ = try await kit.runWholeRecordFloatVacuumMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: testNow)
                Issue.record("the capsule must refuse a storage whose live store has another sidecar")
            } catch let WholeRecordFloatVacuumMigrationError.vacuumFailed(reason) {
                #expect(reason.contains("storeConfigurationMismatch"))
            }
            #expect(try await kindCount(storage, 1) == 2, "the refused lookup deleted nothing")
            #expect(try await graphCount(storage) == 1)
            withExtendedLifetime(mismatched) {}
        }

        let held = try VectorStore.shared(for: storage)
        let report = try await kit.runWholeRecordFloatVacuumMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: testNow)
        #expect(report.floatRows == 2 && report.graphRows == 1)
        #expect(try VectorStore.shared(for: storage) === held,
                "one storage, one store: the lookup after the capsule returns the held instance")
        #expect(try await kindCount(storage, 1) == 0)
    }
}

#endif // GLK_MIGRATION_V1_6_TO_V1_7
