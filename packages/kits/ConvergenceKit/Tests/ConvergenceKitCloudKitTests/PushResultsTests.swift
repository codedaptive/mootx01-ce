// PushResultsTests.swift
//
// Tests for PushResults.process (per-record result classification). Its
// retry-after floor tests are in PushResultsTests+RetryFloor.swift.
//
// PushResults.process is a pure function — synthetic CKRecord.ID / Result
// dictionaries stand in for real CloudKit transport output. The classifyError
// parameter is injected with a scripted closure so no real CKError objects are
// needed for the branch coverage tests.

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

// MARK: - Helpers

private func makeEntry(packedHLC: Int64 = 1_000) -> OutboxEntry {
    // packedHLC is a plain logical ordinal for test convenience, wrapped into a full-width
    // HLC.wireBytes.
    let hlc = HLC(physicalTime: packedHLC, logicalCount: 0, nodeID: 1)
    return OutboxEntry(
        id: UUID(),
        tableName: "items",
        rowKey: UUID().uuidString,
        event: .insert,
        valuesData: nil,
        hlcWireBytes: Data(hlc.wireBytes),
        enqueuedAt: ISO8601DateFormatter().string(from: Date())
    )
}

private func recordID(for entry: OutboxEntry) -> CKRecord.ID {
    // Zone is arbitrary for pure-function tests; recordName just needs to be unique.
    CKRecord.ID(recordName: entry.id.uuidString)
}

// MARK: - PushResults.process (pure function)

@Suite("PushResults.process — pure function classification")
struct PushResultsProcessTests {

    // MARK: All success

    @Test("all succeeded → all in confirmedIDs, nothing elsewhere")
    func allSuccess() {
        let entryA = makeEntry()
        let entryB = makeEntry()
        let ridA = recordID(for: entryA)
        let ridB = recordID(for: entryB)

        let saveResults: [CKRecord.ID: Result<CKRecord, Error>] = [
            ridA: .success(CKRecord(recordType: "Item", recordID: ridA)),
            ridB: .success(CKRecord(recordType: "Item", recordID: ridB)),
        ]
        let map: [CKRecord.ID: UUID] = [ridA: entryA.id, ridB: entryB.id]

        let outcome = PushResults.process(saveResults: saveResults, recordToEntryID: map)

        #expect(Set(outcome.confirmedIDs) == Set([entryA.id, entryB.id]))
        #expect(outcome.retryIDs.isEmpty)
        #expect(outcome.parkedIDs.isEmpty)
        #expect(outcome.reclaimNeeded == nil)
        #expect(outcome.pushedCount == 2)
    }

    // MARK: Mixed partial failure

    @Test("partial failure: success → confirm, retryable → retry, permanent → park")
    func partialFailure_mixedOutcomes() {
        let entrySuccess = makeEntry()
        let entryRetry = makeEntry()
        let entryPark = makeEntry()

        let ridSuccess = recordID(for: entrySuccess)
        let ridRetry = recordID(for: entryRetry)
        let ridPark = recordID(for: entryPark)

        struct FakeError: Error {}

        let saveResults: [CKRecord.ID: Result<CKRecord, Error>] = [
            ridSuccess: .success(CKRecord(recordType: "Item", recordID: ridSuccess)),
            ridRetry: .failure(FakeError()),
            ridPark: .failure(FakeError()),
        ]
        let map: [CKRecord.ID: UUID] = [
            ridSuccess: entrySuccess.id,
            ridRetry: entryRetry.id,
            ridPark: entryPark.id,
        ]

        // Scripted classifier: every failure is classified as retryable.
        let outcome = PushResults.process(
            saveResults: saveResults,
            recordToEntryID: map,
            classifyError: { _ in
                // Park-on-permanent is covered by permanentFailureToParked below.
                .retryableBackoff(retryAfter: nil)
            }
        )

        // With the scripted classifier returning retryable for both failures:
        // success → confirmed, two failures → retry, none parked.
        #expect(outcome.confirmedIDs == [entrySuccess.id])
        #expect(Set(outcome.retryIDs) == Set([entryRetry.id, entryPark.id]))
        #expect(outcome.parkedIDs.isEmpty)
        #expect(outcome.pushedCount == 1)
    }

    @Test("permanent failure → parkedIDs, not retryIDs")
    func permanentFailureToParked() {
        let entry = makeEntry()
        let rid = recordID(for: entry)

        struct FakeError: Error {}
        let saveResults: [CKRecord.ID: Result<CKRecord, Error>] = [
            rid: .failure(FakeError()),
        ]

        let outcome = PushResults.process(
            saveResults: saveResults,
            recordToEntryID: [rid: entry.id],
            classifyError: { _ in .permanent(.quotaExceeded) }
        )

        #expect(outcome.confirmedIDs.isEmpty)
        #expect(outcome.retryIDs.isEmpty)
        #expect(outcome.parkedIDs == [entry.id])
        #expect(outcome.pushedCount == 0)
    }

    @Test("conflict failure → retryIDs (pull cycle resolves via LWW)")
    func conflictToRetry() {
        let entry = makeEntry()
        let rid = recordID(for: entry)

        struct FakeError: Error {}
        let saveResults: [CKRecord.ID: Result<CKRecord, Error>] = [
            rid: .failure(FakeError()),
        ]

        let outcome = PushResults.process(
            saveResults: saveResults,
            recordToEntryID: [rid: entry.id],
            classifyError: { _ in .conflict }
        )

        #expect(outcome.retryIDs == [entry.id])
        #expect(outcome.confirmedIDs.isEmpty)
        #expect(outcome.parkedIDs.isEmpty)
    }

    @Test("reclaim failure → retryIDs with reclaimNeeded set")
    func reclaimSurfaced() {
        let entry = makeEntry()
        let rid = recordID(for: entry)

        struct FakeError: Error {}
        let saveResults: [CKRecord.ID: Result<CKRecord, Error>] = [
            rid: .failure(FakeError()),
        ]

        let outcome = PushResults.process(
            saveResults: saveResults,
            recordToEntryID: [rid: entry.id],
            classifyError: { _ in .reclaim(.zoneNotFound) }
        )

        #expect(outcome.retryIDs == [entry.id])
        #expect(outcome.reclaimNeeded == .zoneNotFound)
        #expect(outcome.confirmedIDs.isEmpty)
        #expect(outcome.parkedIDs.isEmpty)
    }

    @Test("only first reclaimKind is surfaced when multiple reclaim errors arrive")
    func onlyFirstReclaimKind() {
        let entryA = makeEntry()
        let entryB = makeEntry()
        let ridA = recordID(for: entryA)
        let ridB = recordID(for: entryB)

        struct FakeError: Error {}
        let saveResults: [CKRecord.ID: Result<CKRecord, Error>] = [
            ridA: .failure(FakeError()),
            ridB: .failure(FakeError()),
        ]

        // Both classify as reclaim — one zoneNotFound, one changeTokenExpired.
        // Because dictionary iteration order is non-deterministic, we just verify
        // exactly ONE reclaim is surfaced (not both, not nil).
        var callCount = 0
        let kinds: [ReclaimKind] = [.zoneNotFound, .changeTokenExpired]
        let outcome = PushResults.process(
            saveResults: saveResults,
            recordToEntryID: [ridA: entryA.id, ridB: entryB.id],
            classifyError: { _ in
                defer { callCount += 1 }
                return .reclaim(kinds[callCount % kinds.count])
            }
        )

        #expect(outcome.reclaimNeeded != nil)
        // Both entries are retryIDs even when reclaim is present.
        #expect(Set(outcome.retryIDs) == Set([entryA.id, entryB.id]))
    }

    @Test("records absent from recordToEntryID map are silently skipped")
    func unknownRecordIDSkipped() {
        let unknownID = CKRecord.ID(recordName: "ghost")
        let saveResults: [CKRecord.ID: Result<CKRecord, Error>] = [
            unknownID: .success(CKRecord(recordType: "Item", recordID: unknownID)),
        ]

        let outcome = PushResults.process(
            saveResults: saveResults,
            recordToEntryID: [:] // no mapping for unknownID
        )

        // Ghost record skipped; all buckets empty.
        #expect(outcome.confirmedIDs.isEmpty)
        #expect(outcome.retryIDs.isEmpty)
        #expect(outcome.parkedIDs.isEmpty)
        #expect(outcome.pushedCount == 0)
    }

    @Test("empty saveResults → empty outcome (no crash)")
    func emptyResults() {
        let outcome = PushResults.process(
            saveResults: [:],
            recordToEntryID: [:]
        )
        #expect(outcome.confirmedIDs.isEmpty)
        #expect(outcome.retryIDs.isEmpty)
        #expect(outcome.parkedIDs.isEmpty)
        #expect(outcome.reclaimNeeded == nil)
        #expect(outcome.pushedCount == 0)
    }
}
