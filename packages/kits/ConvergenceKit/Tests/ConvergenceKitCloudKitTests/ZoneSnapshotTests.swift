// ZoneSnapshotTests.swift
//
// Test suite for ZoneSnapshot.swift and ZonePushProof.swift.
//
// No real CloudKit network — all tests drive the public API through fake
// CloudKitDatabaseProtocol conformers constructed entirely in-process.
//
// Test groups:
//   (a) Snapshot pagination: multi-page fake yields exact combined inventory;
//       token chaining is verified (each fetch receives the prior page's token).
//   (b) Inventory diff between two snapshots detects changed records.
//   (c) Per-record HLC decode under BOTH representations; max floor correctness
//       (golden values); logicalCount > 4095 exact under fullWidthV2.
//   (d) Snapshot has no side effects: no modifyRecords calls; Storage never
//       accepted (API signature has no Storage parameter).
//   (e) Push proof: batch success → per-record HLCs + floor + fingerprint echo;
//       partial failure → typed per-record failures, no batch-success claim;
//       result/batch mismatch → ZonePushProofError.resultMismatch;
//       idempotent retry after subset failure → converges, no duplicate effects;
//       tombstone deletes proven in deleteResults.
//   (f) Readback independence: snapshot after push sees exactly the pushed records,
//       confirming the snapshot serves as independent readback.
//   (g) Manifest-scoped exclusion: non-manifest zone inhabitants are excluded, not errors.
//
// This file holds group (f). The others are in SnapshotPaginationTests.swift (a),
// InventoryDiffTests.swift (b), HLCDecodeAndFloorTests.swift (c),
// SnapshotNoSideEffectsTests.swift (d), PushProofTests.swift (e) and
// ManifestScopedExclusionTests.swift (g). The fakes are SinglePageFake.swift,
// MultiPageFake.swift, PushAndSnapshotFake.swift and PartialFailFake.swift; the
// shared helpers are in ZoneSnapshotFixtures.swift.

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
import SubstrateTypes

// MARK: - Shared helpers

private func testZone() -> CKRecordZone.ID {
    CKRecordZone.ID(zoneName: "TestV2Zone", ownerName: CKCurrentUserDefaultName)
}

// MARK: - (f) Readback independence

@Suite("(f) Readback independence: snapshot after push sees exactly the pushed records")
struct ReadbackIndependenceTests {
    let zone = testZone()
    let manifest = testManifest(representation: .fullWidthV2)
    let fingerprint = "readback-fingerprint".data(using: .utf8)!

    @Test("snapshot after push sees all pushed records in inventory with correct HLCs")
    func snapshotSeesAllPushedRecords() async throws {
        let rows = (0..<4).map { _ in UUID() }
        let hlcs = rows.enumerated().map { i, _ in
            HLC(physicalTime: 1_784_000_000_000 + Int64(i + 1) * 50, logicalCount: 70_000 + Int32(i), nodeID: 3)
        }
        let records = try zip(rows, hlcs).map { rowKey, hlc in
            try makeRecord(rowKey: rowKey, hlc: hlc, representation: .fullWidthV2, zone: zone)
        }

        // PushAndSnapshotFake is stateful: modifyRecords persists to store;
        // fetchZoneChanges returns all stored records.
        let fake = PushAndSnapshotFake()

        // Push the batch.
        let proof = try await pushZoneBatch(
            records: records,
            deletions: [],
            batchFingerprint: fingerprint,
            manifest: manifest,
            database: fake
        )
        #expect(proof.batchSuccess)

        // Independent readback via snapshot — uses the same fake's fetchZoneChanges.
        let snap = try await takeZoneSnapshot(zoneID: zone, manifest: manifest, database: fake)

        // Snapshot must see exactly the pushed records in inventory.
        #expect(snap.inventory.count == rows.count, "snapshot must see all pushed records")
        for rowKey in rows {
            let found = snap.inventory.contains(where: { $0.recordName == rowKey.uuidString })
            #expect(found, "pushed record \(rowKey.uuidString.prefix(8)) must appear in snapshot inventory")
        }

        // Per-record HLCs from snapshot must match the pushed HLCs.
        for (rowKey, hlc) in zip(rows, hlcs) {
            let gotHLC = try #require(snap.recordHLCs[rowKey.uuidString])
            #expect(gotHLC.physicalTime == hlc.physicalTime)
            #expect(gotHLC.logicalCount == hlc.logicalCount, "logicalCount 70000+ must round-trip via snapshot under fullWidthV2")
            #expect(gotHLC.nodeID == hlc.nodeID)
        }

        // Floor of the snapshot must equal the max HLC across all pushed records.
        let expectedFloor = hlcs.max()!
        #expect(snap.hlcFloor == expectedFloor, "snapshot floor must equal max pushed HLC")
    }

    @Test("snapshot after tombstone push removes the tombstoned record")
    func snapshotAfterTombstonePushRemovesRecord() async throws {
        // Push a live record, then push its tombstone, then snapshot — must see empty inventory.
        let rowKey = UUID()
        let liveHLC = HLC(physicalTime: 1_784_000_000_100, logicalCount: 1, nodeID: 1)
        let tombHLC = HLC(physicalTime: 1_784_000_000_200, logicalCount: 1, nodeID: 1)
        let liveRec = try makeRecord(rowKey: rowKey, hlc: liveHLC, representation: .fullWidthV2, zone: zone)
        let tombstone = CKRecordMapping.tombstoneRecord(
            rowKey: rowKey,
            table: "items",
            kitID: "snap_test",
            deleteHLC: tombHLC,
            schemaVersion: 1,
            zone: zone,
            representation: .fullWidthV2
        )

        let fake = PushAndSnapshotFake()

        // Push live record.
        _ = try await pushZoneBatch(records: [liveRec], deletions: [], batchFingerprint: fingerprint, manifest: manifest, database: fake)

        // Snapshot after live push — must see 1 record.
        let snap1 = try await takeZoneSnapshot(zoneID: zone, manifest: manifest, database: fake)
        #expect(snap1.inventory.count == 1)

        // Push tombstone (typed tombstone CKRecord, not raw ID deletion).
        _ = try await pushZoneBatch(records: [tombstone], deletions: [], batchFingerprint: fingerprint, manifest: manifest, database: fake)

        // Snapshot after tombstone push — must see 0 live records.
        let snap2 = try await takeZoneSnapshot(zoneID: zone, manifest: manifest, database: fake)
        #expect(snap2.inventory.isEmpty, "snapshot after tombstone push must see no live records")
    }
}
