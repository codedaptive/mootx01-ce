// HLCDecodeAndFloorTests.swift
//
// Zone snapshot test group (c): per-record HLC decode under both representations
// and max-floor correctness (golden values). See ZoneSnapshotTests.swift.

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
import SubstrateTypes


private func testZone() -> CKRecordZone.ID {
    CKRecordZone.ID(zoneName: "TestV2Zone", ownerName: CKCurrentUserDefaultName)
}

// MARK: - (c) HLC decode and floor correctness

@Suite("(c) Per-record HLC decode and floor correctness — both representations")
struct HLCDecodeAndFloorTests {
    let zone = testZone()

    @Test("legacyPacked representation: per-record HLC decoded correctly")
    func legacyPackedHLCDecode() async throws {
        let manifest = testManifest(representation: .legacyPacked)
        let row1 = UUID()
        let row2 = UUID()
        let hlc1 = HLC(physicalTime: 1_784_000_000_100, logicalCount: 10, nodeID: 2)
        let hlc2 = HLC(physicalTime: 1_784_000_000_200, logicalCount: 20, nodeID: 3)
        let rec1 = try makeRecord(rowKey: row1, hlc: hlc1, representation: .legacyPacked, zone: zone)
        let rec2 = try makeRecord(rowKey: row2, hlc: hlc2, representation: .legacyPacked, zone: zone)

        let fake = SinglePageFake(records: [rec1, rec2])
        let snap = try await takeZoneSnapshot(zoneID: zone, manifest: manifest, database: fake)

        let got1 = try #require(snap.recordHLCs[row1.uuidString])
        let got2 = try #require(snap.recordHLCs[row2.uuidString])
        // logicalCount 10 and 20 are within the 12-bit domain (≤4095), so no truncation.
        #expect(got1.physicalTime == hlc1.physicalTime)
        #expect(got1.logicalCount == hlc1.logicalCount)
        #expect(got1.nodeID == hlc1.nodeID)
        #expect(got2.physicalTime == hlc2.physicalTime)
        #expect(got2.logicalCount == hlc2.logicalCount)
        #expect(got2.nodeID == hlc2.nodeID)
    }

    @Test("fullWidthV2 representation: logicalCount > 4095 exact (golden value)")
    func fullWidthV2LogicalCountOver4095Exact() async throws {
        // Golden value: logicalCount = 70_000 (well above 4095 legacyPacked ceiling).
        // Under fullWidthV2 this must survive byte-exact. The snapshot must decode
        // and report it correctly — this is the core v2 contract.
        let manifest = testManifest(representation: .fullWidthV2)
        let rowKey = UUID()
        // physicalTime = 1_784_477_500_577 (real 2026-ish wall-clock ms)
        let hlc = HLC(physicalTime: 1_784_477_500_577, logicalCount: 70_000, nodeID: 7)
        let rec = try makeRecord(rowKey: rowKey, hlc: hlc, representation: .fullWidthV2, zone: zone)

        let fake = SinglePageFake(records: [rec])
        let snap = try await takeZoneSnapshot(zoneID: zone, manifest: manifest, database: fake)

        let got = try #require(snap.recordHLCs[rowKey.uuidString])
        #expect(got.physicalTime == 1_784_477_500_577, "physicalTime must be byte-exact under fullWidthV2")
        #expect(got.logicalCount == 70_000, "logicalCount 70000 must survive fullWidthV2 — golden value")
        #expect(got.nodeID == 7, "nodeID must be byte-exact under fullWidthV2")
    }

    @Test("legacyPacked floor: max is correctly identified (golden value)")
    func legacyPackedFloorGoldenValue() async throws {
        let manifest = testManifest(representation: .legacyPacked)
        let rows = (0..<4).map { _ in UUID() }
        // Physical times chosen so the max is unambiguous: 1_784_000_000_400.
        let physTimes: [Int64] = [1_784_000_000_100, 1_784_000_000_200, 1_784_000_000_400, 1_784_000_000_300]
        let records = try zip(rows, physTimes).map { rowKey, phys in
            try makeRecord(
                rowKey: rowKey,
                hlc: HLC(physicalTime: phys, logicalCount: 1, nodeID: 1),
                representation: .legacyPacked,
                zone: zone
            )
        }
        let fake = SinglePageFake(records: records)
        let snap = try await takeZoneSnapshot(zoneID: zone, manifest: manifest, database: fake)
        // The floor (max HLC) must have physicalTime = 1_784_000_000_400.
        #expect(snap.hlcFloor.physicalTime == 1_784_000_000_400, "floor must be the max physicalTime across all records — golden value")
    }

    @Test("fullWidthV2 floor: max across logicalCount > 4095 values (golden value)")
    func fullWidthV2FloorGoldenValue() async throws {
        let manifest = testManifest(representation: .fullWidthV2)
        let rows = (0..<3).map { _ in UUID() }
        // logicalCount values: 70_000, 50_000, 99_999. Same physicalTime, same nodeID.
        // Floor must be the record with logicalCount = 99_999.
        let logicals: [Int32] = [70_000, 50_000, 99_999]
        let records = try zip(rows, logicals).map { rowKey, logical in
            try makeRecord(
                rowKey: rowKey,
                hlc: HLC(physicalTime: 1_784_477_500_577, logicalCount: logical, nodeID: 3),
                representation: .fullWidthV2,
                zone: zone
            )
        }
        let fake = SinglePageFake(records: records)
        let snap = try await takeZoneSnapshot(zoneID: zone, manifest: manifest, database: fake)
        // Floor must be the record with logicalCount = 99_999 (highest in same physicalTime).
        #expect(snap.hlcFloor.logicalCount == 99_999, "floor must be the max logicalCount — golden value under fullWidthV2")
    }

    @Test("empty zone: hlcFloor is HLC.zero")
    func emptyZoneFloorIsZero() async throws {
        let manifest = testManifest(representation: .fullWidthV2)
        let fake = SinglePageFake(records: [])
        let snap = try await takeZoneSnapshot(zoneID: zone, manifest: manifest, database: fake)
        #expect(snap.hlcFloor == .zero, "empty zone must return HLC.zero floor")
    }

    @Test("tombstone HLC does NOT contribute to the floor — floor covers live records only")
    func tombstoneHLCExcludedFromFloor() async throws {
        // Live record with low HLC; tombstone with much higher HLC.
        // Floor must be the live record's HLC, not the tombstone's.
        let manifest = testManifest(representation: .fullWidthV2)
        let liveRow = UUID()
        let deadRow = UUID()
        let liveHLC = HLC(physicalTime: 1_784_000_000_100, logicalCount: 1, nodeID: 1)
        let tombHLC = HLC(physicalTime: 9_999_999_999_999, logicalCount: 99_999, nodeID: 15)

        let liveRec = try makeRecord(rowKey: liveRow, hlc: liveHLC, representation: .fullWidthV2, zone: zone)
        let tombstone = CKRecordMapping.tombstoneRecord(
            rowKey: deadRow,
            table: "items",
            kitID: "snap_test",
            deleteHLC: tombHLC,
            schemaVersion: 1,
            zone: zone,
            representation: .fullWidthV2
        )

        let fake = SinglePageFake(records: [liveRec, tombstone])
        let snap = try await takeZoneSnapshot(zoneID: zone, manifest: manifest, database: fake)

        // The tombstone must not appear in inventory.
        #expect(snap.inventory.count == 1, "only the live record must appear in inventory")
        #expect(snap.inventory.first?.recordName == liveRow.uuidString)

        // The floor must be the live record's HLC — tombstone HLC (9_999_...) is excluded.
        #expect(snap.hlcFloor.physicalTime == liveHLC.physicalTime, "floor must be liveHLC.physicalTime, not tombstoneHLC")
        #expect(snap.hlcFloor.physicalTime != tombHLC.physicalTime, "tombstone HLC must NOT contribute to floor")
    }

    @Test("raw-ID deletion HLC is absent (no HLC from deletedRecordIDs) — floor covers live only")
    func rawIDDeletionNoHLCContribution() async throws {
        let manifest = testManifest(representation: .fullWidthV2)
        let liveRow = UUID()
        let deletedRow = UUID()
        let liveHLC = HLC(physicalTime: 1_784_000_000_100, logicalCount: 1, nodeID: 1)
        let liveRec = try makeRecord(rowKey: liveRow, hlc: liveHLC, representation: .fullWidthV2, zone: zone)
        let deletedID = CKRecord.ID(recordName: deletedRow.uuidString, zoneID: zone)

        // Return one live record and one raw-ID deletion.
        final class LivePlusDeleteFake: CloudKitDatabaseProtocol {
            let rec: CKRecord; let del: CKRecord.ID
            init(_ rec: CKRecord, _ del: CKRecord.ID) { self.rec = rec; self.del = del }
            func fetchZoneChanges(inZoneWith: CKRecordZone.ID, since: CKServerChangeToken?) async throws -> CloudKitZoneChanges {
                CloudKitZoneChanges(modifiedRecords: [rec], deletedRecordIDs: [del], changeToken: nil, moreComing: false)
            }
            func modifyRecords(saving: [CKRecord], deleting: [CKRecord.ID], savePolicy: CKModifyRecordsOperation.RecordSavePolicy, atomically: Bool) async throws -> (saveResults: [CKRecord.ID: Result<CKRecord, any Error>], deleteResults: [CKRecord.ID: Result<Void, any Error>]) { ([:], [:]) }
            func fetch(withRecordIDs: [CKRecord.ID]) async throws -> [CKRecord.ID: Result<CKRecord, any Error>] { [:] }
            func modifyRecordZones(saving: [CKRecordZone], deleting: [CKRecordZone.ID]) async throws -> (saveResults: [CKRecordZone.ID: Result<CKRecordZone, any Error>], deleteResults: [CKRecordZone.ID: Result<Void, any Error>]) { ([:], [:]) }
            func modifySubscriptions(saving: [CKSubscription], deleting: [CKSubscription.ID]) async throws -> (saveResults: [CKSubscription.ID: Result<CKSubscription, any Error>], deleteResults: [CKSubscription.ID: Result<Void, any Error>]) { ([:], [:]) }
        }

        let fake = LivePlusDeleteFake(liveRec, deletedID)
        let snap = try await takeZoneSnapshot(zoneID: zone, manifest: manifest, database: fake)
        // Only the live record's HLC contributes to the floor.
        #expect(snap.hlcFloor == liveHLC, "floor must be the live record's HLC only")
        #expect(snap.recordHLCs[deletedRow.uuidString] == nil, "raw-ID deleted record must not appear in recordHLCs")
    }
}
