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


@Suite("WholeRecordFloatVacuumMigration", .serialized)
struct WholeRecordFloatVacuumMigrationTests {


    @Test
    func v1_6EstateLosesFloatAndGraphRowsAndKeepsTheRest() async throws {
        let storage = inMemory()
        let (kit, handle) = try await makeEstate(storage: storage, stampedAt: .v1_6)
        #expect(try await kindCount(storage, 0) == 2)
        #expect(try await kindCount(storage, 1) == 2)
        #expect(try await kindCount(storage, 2) == 2)
        #expect(try await graphCount(storage) == 1)
        #expect(try await claimLanes(storage) == [0, 1])
        let before = try await orderedIDs(storage)
        #expect(before == ["i1", "i2"])

        let prep = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: testNow)
        #expect(prep.format == .current)
        #expect(prep.migrated == true)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .current)
        #expect(try await kindCount(storage, 0) == 2)
        #expect(try await kindCount(storage, 1) == 0)
        #expect(try await kindCount(storage, 2) == 2)
        #expect(try await graphCount(storage) == 0)
        #expect(try await claimLanes(storage) == [0])
        #expect(try await orderedIDs(storage) == before)
        let marks = try await storage.rowStore.query(table: "glk_upgrade_pending", where: nil)
        #expect(marks.map { $0["step"] } == [.text("whole-record-vacuum")])
    }

    @Test func failedFloatDeleteLeavesTheVacuumMarkPending() async throws {
        let storage = MigrationRecordingStorage(inMemory())
        let (kit, handle) = try await makeEstate(storage: storage, stampedAt: .v1_6)
        storage.reset()
        storage.failingDeleteTable = "vectors"
        await #expect(throws: WholeRecordFloatVacuumMigrationError.self) {
            try await kit.runWholeRecordFloatVacuumMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: testNow)
        }
        let calls = storage.calls
        let mark = try #require(calls.firstIndex(of: "upsert:glk_upgrade_pending"))
        let deletion = try #require(calls.firstIndex(of: "delete:vectors"))
        #expect(mark < deletion)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_6)
        let marks = try await storage.rowStore.query(table: "glk_upgrade_pending", where: nil)
        #expect(marks.map { $0["step"] } == [.text("whole-record-vacuum")])
    }


    @Test
    func reportCarriesTheCountsAndASecondRunIsANoOp() async throws {
        let storage = inMemory()
        let (kit, handle) = try await makeEstate(storage: storage, stampedAt: .v1_6)
        let first = try await kit.runWholeRecordFloatVacuumMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: testNow)
        #expect(first == WholeRecordFloatVacuumMigrationReport(
            floatRows: 2, graphRows: 1, claimsReleased: 1, vacuumed: true, format: .v1_7))
        let second = try await kit.runWholeRecordFloatVacuumMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: testNow)
        #expect(second == WholeRecordFloatVacuumMigrationReport(
            floatRows: 0, graphRows: 0, claimsReleased: 0, vacuumed: true, format: .v1_7))
        let prep = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: testNow)
        #expect(prep.format == .current)
        #expect(prep.migrated == true)
        #expect(try await kindCount(storage, 0) == 2)
        #expect(try await kindCount(storage, 2) == 2)
        #expect(try await claimLanes(storage) == [0])
    }


    @Test
    func formatValuesArePinned() {
        #expect(EstateFormatVersion.v1_7 == EstateFormatVersion(major: 1, minor: 7))
        #expect(EstateFormatVersion.v1_6 < EstateFormatVersion.v1_7)
        #expect(EstateFormatVersion.v1_7 < EstateFormatVersion.current)
    }

}

#endif // GLK_MIGRATION_V1_6_TO_V1_7
