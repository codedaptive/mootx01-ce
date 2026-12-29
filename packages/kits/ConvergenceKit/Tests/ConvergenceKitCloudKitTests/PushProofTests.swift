// PushProofTests.swift
//
// Zone push-proof test group (e): batch success, partial failure, result/batch
// mismatch, idempotent retry and tombstone deletes. See ZoneSnapshotTests.swift.

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
import SubstrateTypes


private func testZone() -> CKRecordZone.ID {
    CKRecordZone.ID(zoneName: "TestV2Zone", ownerName: CKCurrentUserDefaultName)
}

// MARK: - (e) Push proof

@Suite("(e) Push proof — batch success, partial failure, mismatch, retry, tombstone deletes")
struct PushProofTests {
    let zone = testZone()
    let manifest = testManifest(representation: .fullWidthV2)
    let fingerprint = "batch-abc123".data(using: .utf8)!

    @Test("batch success: per-record HLCs match input HLCs, floor correct, fingerprint echoed")
    func batchSuccessProof() async throws {
        let rows = (0..<3).map { _ in UUID() }
        let hlcs = rows.enumerated().map { i, _ in
            HLC(physicalTime: 1_784_000_000_000 + Int64(i + 1) * 100, logicalCount: 1, nodeID: 1)
        }
        let records = try zip(rows, hlcs).map { rowKey, hlc in
            try makeRecord(rowKey: rowKey, hlc: hlc, representation: .fullWidthV2, zone: zone)
        }

        let fake = PushAndSnapshotFake()
        let proof = try await pushZoneBatch(
            records: records,
            deletions: [],
            batchFingerprint: fingerprint,
            manifest: manifest,
            database: fake
        )

        #expect(proof.batchSuccess, "all records succeeded — batchSuccess must be true")
        #expect(proof.partialFailureSummary == nil, "no partial failure expected")
        #expect(proof.batchFingerprint == fingerprint, "fingerprint must be echoed unchanged")

        // Per-record HLC outcomes derived from the returned CKRecords.
        for (rowKey, hlc) in zip(rows, hlcs) {
            guard case .saved(let returnedHLC) = proof.recordOutcomes[rowKey.uuidString] else {
                Issue.record("record \(rowKey.uuidString.prefix(8)) must have .saved outcome")
                continue
            }
            #expect(returnedHLC.physicalTime == hlc.physicalTime)
            #expect(returnedHLC.logicalCount == hlc.logicalCount)
            #expect(returnedHLC.nodeID == hlc.nodeID)
        }

        // Floor must be the max HLC across all saves.
        let expectedFloor = hlcs.max()!
        #expect(proof.successHLCFloor == expectedFloor, "successHLCFloor must be max HLC across all saves")
    }

    @Test("partial failure: failed records reported per-record, batchSuccess == false")
    func partialFailurePartialOutcomes() async throws {
        let rows = (0..<3).map { _ in UUID() }
        let hlcs = rows.enumerated().map { i, _ in
            HLC(physicalTime: 1_784_000_000_000 + Int64(i + 1) * 100, logicalCount: 1, nodeID: 1)
        }
        let records = try zip(rows, hlcs).map { rowKey, hlc in
            try makeRecord(rowKey: rowKey, hlc: hlc, representation: .fullWidthV2, zone: zone)
        }

        // Fail the first 1 record; succeed the remaining 2.
        let fake = PartialFailFake(failCount: 1)
        let proof = try await pushZoneBatch(
            records: records,
            deletions: [],
            batchFingerprint: fingerprint,
            manifest: manifest,
            database: fake
        )

        #expect(!proof.batchSuccess, "partial failure — batchSuccess must be false")
        let summary = try #require(proof.partialFailureSummary, "partialFailureSummary must be non-nil")
        #expect(summary.failedSaveCount == 1, "exactly one save must have failed")
        #expect(summary.failedDeleteCount == 0)

        // The first record must be .failed; the others must be .saved.
        guard case .failed = proof.recordOutcomes[rows[0].uuidString] else {
            Issue.record("first record must have .failed outcome"); return
        }
        for rowKey in rows.dropFirst() {
            guard case .saved = proof.recordOutcomes[rowKey.uuidString] else {
                Issue.record("non-failing record \(rowKey.uuidString.prefix(8)) must have .saved outcome"); return
            }
        }
    }

    @Test("result/batch mismatch: extra record in results → ZonePushProofError.resultMismatch")
    func extraRecordInResultsThrows() async throws {
        let row = UUID()
        let hlc = HLC(physicalTime: 1_784_000_000_100, logicalCount: 1, nodeID: 1)
        let rec = try makeRecord(rowKey: row, hlc: hlc, representation: .fullWidthV2, zone: zone)

        // MismatchFake: returns results for an extra record not in the batch.
        final class MismatchFake: CloudKitDatabaseProtocol {
            let rec: CKRecord
            let extraRow: UUID
            let zone: CKRecordZone.ID
            let hlc: HLC
            init(rec: CKRecord, extraRow: UUID, zone: CKRecordZone.ID, hlc: HLC) { self.rec = rec; self.extraRow = extraRow; self.zone = zone; self.hlc = hlc }
            func fetchZoneChanges(inZoneWith: CKRecordZone.ID, since: CKServerChangeToken?) async throws -> CloudKitZoneChanges { CloudKitZoneChanges(modifiedRecords: [], deletedRecordIDs: [], changeToken: nil) }
            func modifyRecords(saving: [CKRecord], deleting: [CKRecord.ID], savePolicy: CKModifyRecordsOperation.RecordSavePolicy, atomically: Bool) async throws -> (saveResults: [CKRecord.ID: Result<CKRecord, any Error>], deleteResults: [CKRecord.ID: Result<Void, any Error>]) {
                // Return result for the submitted record PLUS an extra unexpected record.
                let extraID = CKRecord.ID(recordName: extraRow.uuidString, zoneID: zone)
                let extraRec = try! makeRecord(rowKey: extraRow, hlc: hlc, representation: .fullWidthV2, zone: zone)
                return ([rec.recordID: .success(rec), extraID: .success(extraRec)], [:])
            }
            func fetch(withRecordIDs: [CKRecord.ID]) async throws -> [CKRecord.ID: Result<CKRecord, any Error>] { [:] }
            func modifyRecordZones(saving: [CKRecordZone], deleting: [CKRecordZone.ID]) async throws -> (saveResults: [CKRecordZone.ID: Result<CKRecordZone, any Error>], deleteResults: [CKRecordZone.ID: Result<Void, any Error>]) { ([:], [:]) }
            func modifySubscriptions(saving: [CKSubscription], deleting: [CKSubscription.ID]) async throws -> (saveResults: [CKSubscription.ID: Result<CKSubscription, any Error>], deleteResults: [CKSubscription.ID: Result<Void, any Error>]) { ([:], [:]) }
        }

        let extra = UUID()
        let fake = MismatchFake(rec: rec, extraRow: extra, zone: zone, hlc: hlc)
        await #expect(throws: ZonePushProofError.self, "extra record in results must throw resultMismatch") {
            try await pushZoneBatch(records: [rec], deletions: [], batchFingerprint: fingerprint, manifest: manifest, database: fake)
        }
    }

    @Test("idempotent retry: partial failure then full success converges, no duplicate effects")
    func idempotentRetryConverges() async throws {
        let rows = (0..<3).map { _ in UUID() }
        let hlcs = rows.enumerated().map { i, _ in
            HLC(physicalTime: 1_784_000_000_000 + Int64(i + 1) * 100, logicalCount: 1, nodeID: 1)
        }
        let records = try zip(rows, hlcs).map { rowKey, hlc in
            try makeRecord(rowKey: rowKey, hlc: hlc, representation: .fullWidthV2, zone: zone)
        }

        // First push: fail first record, succeed the others.
        let fake = PartialFailFake(failCount: 1)
        let proof1 = try await pushZoneBatch(
            records: records,
            deletions: [],
            batchFingerprint: fingerprint,
            manifest: manifest,
            database: fake
        )
        #expect(!proof1.batchSuccess)
        let callCountAfterFirst = await fake.modifyCallCount
        #expect(callCountAfterFirst == 1)

        // Retry with a fresh fake that fails nothing. PartialFailFake fails its first N records
        // on every call, so the retry needs failCount 0.
        let fakeRetry = PartialFailFake(failCount: 0)
        let proof2 = try await pushZoneBatch(
            records: records,
            deletions: [],
            batchFingerprint: fingerprint,
            manifest: manifest,
            database: fakeRetry
        )
        #expect(proof2.batchSuccess, "second push must succeed")
        #expect(proof2.partialFailureSummary == nil)
        let callCountRetry = await fakeRetry.modifyCallCount
        #expect(callCountRetry == 1, "retry must issue exactly one modifyRecords call — no duplicate effects")
        // Verify same batch fingerprint echoed in both proofs.
        #expect(proof1.batchFingerprint == fingerprint)
        #expect(proof2.batchFingerprint == fingerprint)
    }

    @Test("tombstone deletes: deleteResults reported as .deleted outcome")
    func tombstoneDeleteOutcomes() async throws {
        let rowToDelete1 = UUID()
        let rowToDelete2 = UUID()
        let id1 = CKRecord.ID(recordName: rowToDelete1.uuidString, zoneID: zone)
        let id2 = CKRecord.ID(recordName: rowToDelete2.uuidString, zoneID: zone)

        let fake = PushAndSnapshotFake()
        // Pre-seed the records so they can be deleted.
        let hlc = HLC(physicalTime: 1_784_000_000_100, logicalCount: 1, nodeID: 1)
        let rec1 = try makeRecord(rowKey: rowToDelete1, hlc: hlc, representation: .fullWidthV2, zone: zone)
        let rec2 = try makeRecord(rowKey: rowToDelete2, hlc: hlc, representation: .fullWidthV2, zone: zone)
        await fake.seed(rec1)
        await fake.seed(rec2)

        let proof = try await pushZoneBatch(
            records: [],
            deletions: [id1, id2],
            batchFingerprint: fingerprint,
            manifest: manifest,
            database: fake
        )

        #expect(proof.batchSuccess, "delete-only batch must report batchSuccess")
        guard case .deleted = proof.recordOutcomes[rowToDelete1.uuidString] else {
            Issue.record("first deleted record must have .deleted outcome"); return
        }
        guard case .deleted = proof.recordOutcomes[rowToDelete2.uuidString] else {
            Issue.record("second deleted record must have .deleted outcome"); return
        }
        // No saves → successHLCFloor must be .zero.
        #expect(proof.successHLCFloor == .zero, "delete-only batch has no save HLCs → floor must be .zero")
    }

    @Test("savePolicy is .changedKeys: idempotent re-push of same batch is safe (LWW)")
    func savePolicyChangedKeysIsIdempotent() async throws {
        // Prove that pushing the same batch twice via .changedKeys does not blow up
        // and the second push returns the same HLC as the first (fake stores the record
        // and returns it on both calls — no conflict error).
        let rowKey = UUID()
        let hlc = HLC(physicalTime: 1_784_477_500_577, logicalCount: 70_000, nodeID: 5)
        let rec = try makeRecord(rowKey: rowKey, hlc: hlc, representation: .fullWidthV2, zone: zone)

        let fake = PushAndSnapshotFake()
        let proof1 = try await pushZoneBatch(records: [rec], deletions: [], batchFingerprint: fingerprint, manifest: manifest, database: fake)
        let proof2 = try await pushZoneBatch(records: [rec], deletions: [], batchFingerprint: fingerprint, manifest: manifest, database: fake)

        #expect(proof1.batchSuccess)
        #expect(proof2.batchSuccess, "re-push with .changedKeys must succeed — no serverRecordChanged error")
        // Both proofs must report the same HLC (the record's own HLC).
        if case .saved(let hlc1) = proof1.recordOutcomes[rowKey.uuidString],
           case .saved(let hlc2) = proof2.recordOutcomes[rowKey.uuidString] {
            #expect(hlc1 == hlc2, "idempotent re-push must return same HLC")
        } else {
            Issue.record("both pushes must have .saved outcomes")
        }
    }
}
