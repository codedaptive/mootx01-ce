// SnapshotPaginationTests.swift
//
// Zone snapshot test group (a): a multi-page fake yields the exact combined
// inventory, and the fetch loop issues one call per page. See ZoneSnapshotTests.swift.

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
import SubstrateTypes


private func testZone() -> CKRecordZone.ID {
    CKRecordZone.ID(zoneName: "TestV2Zone", ownerName: CKCurrentUserDefaultName)
}

// MARK: - (a) Pagination

@Suite("(a) Snapshot pagination — multi-page fake yields exact combined inventory")
struct SnapshotPaginationTests {
    let zone = testZone()
    let manifest = testManifest()

    @Test("single-page fake: snapshot returns all records, fetchZoneChanges called once")
    func singlePageInventory() async throws {
        let rowA = UUID()
        let rowB = UUID()
        let hlcA = HLC(physicalTime: 1_784_000_000_100, logicalCount: 1, nodeID: 1)
        let hlcB = HLC(physicalTime: 1_784_000_000_200, logicalCount: 1, nodeID: 1)
        let recA = try makeRecord(rowKey: rowA, hlc: hlcA, representation: .fullWidthV2, zone: zone)
        let recB = try makeRecord(rowKey: rowB, hlc: hlcB, representation: .fullWidthV2, zone: zone)

        let fake = SinglePageFake(records: [recA, recB])
        let snap = try await takeZoneSnapshot(zoneID: zone, manifest: manifest, database: fake)

        #expect(snap.inventory.count == 2)
        #expect(snap.inventory.contains(ZoneRecordIdentity(recordType: "snap_test_items", recordName: rowA.uuidString)))
        #expect(snap.inventory.contains(ZoneRecordIdentity(recordType: "snap_test_items", recordName: rowB.uuidString)))
        let callCount = await fake.fetchCallCount
        #expect(callCount == 1, "single-page fake must trigger exactly one fetch")
    }

    @Test("multi-page fake: snapshot combines both pages into exact inventory")
    func multiPageInventoryCombined() async throws {
        let rows = (0..<6).map { _ in UUID() }
        let hlcs = rows.enumerated().map { i, _ in
            HLC(physicalTime: 1_784_000_000_000 + Int64(i) * 100, logicalCount: 1, nodeID: 1)
        }
        let records = try zip(rows, hlcs).map { rowKey, hlc in
            try makeRecord(rowKey: rowKey, hlc: hlc, representation: .fullWidthV2, zone: zone)
        }

        let page1 = Array(records.prefix(3))
        let page2 = Array(records.suffix(3))
        let fake = MultiPageFake(page1: page1, page2: page2)

        let snap = try await takeZoneSnapshot(zoneID: zone, manifest: manifest, database: fake)

        // All 6 records from both pages must appear in the combined inventory.
        #expect(snap.inventory.count == 6)
        for rowKey in rows {
            let found = snap.inventory.contains(where: { $0.recordName == rowKey.uuidString })
            #expect(found, "row \(rowKey.uuidString.prefix(8)) must appear in combined inventory")
        }

        // Two fetch calls: page 1 (moreComing=true) and page 2 (moreComing=false).
        // MultiPageFake uses call-count rather than token identity; both calls receive
        // token=nil because CKServerChangeToken is not constructible in tests, and the
        // snapshot loop passes whatever changeToken the fake returned (nil) to the next call.
        let callCount = await fake.fetchCallCount
        #expect(callCount == 2, "multi-page fake must trigger exactly two fetches")
        let tokensReceived = await fake.fetchTokensReceived
        #expect(tokensReceived[0] == nil, "first fetch must start with nil token")
        // The second fetch receives nil because page 1 returned nil changeToken.
        // The loop still issued the call because moreComing=true, which is the
        // correct pagination behavior regardless of token value.
        #expect(tokensReceived.count == 2, "loop must issue second fetch after moreComing=true")
    }

    @Test("moreComing=false on first page: exactly one fetch is issued")
    func moreComingFalseOnFirstPage() async throws {
        let fake = SinglePageFake(records: [])
        let snap = try await takeZoneSnapshot(zoneID: zone, manifest: manifest, database: fake)
        #expect(snap.inventory.isEmpty)
        let callCount = await fake.fetchCallCount
        #expect(callCount == 1)
    }
}
