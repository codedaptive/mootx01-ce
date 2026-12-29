// PushResultsTests+RetryFloor.swift
//
// PushResults.process retry-after floor: the largest usable retryable hint in a
// batch, clamped to the idle-tier interval, becomes retryAfterFloorMs. The
// classification tests are in PushResultsTests.swift.
//
// The classifyError parameter is injected with `classifyScripted`, so no real
// CKError objects are needed.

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

// MARK: - Scripted classification for the retry-after floor

/// A failure whose CKErrorClass `classifyScripted` returns verbatim, so a test names the
/// class it needs without building a CKError.
private enum ScriptedFailure: Error {
    /// Classified `.retryableBackoff(retryAfter: seconds)`.
    case retryable(seconds: Double?)
    /// Classified `.conflict`.
    case conflict
    /// Classified `.permanent(.quotaExceeded)`.
    case permanent
    /// Classified `.reclaim(.zoneNotFound)`.
    case reclaim
}

/// Classifier for `ScriptedFailure`. Any other error is a retryable failure with no hint.
private func classifyScripted(_ error: Error) -> CKErrorClass {
    switch error as? ScriptedFailure {
    case .retryable(let seconds): return .retryableBackoff(retryAfter: seconds)
    case .conflict: return .conflict
    case .permanent: return .permanent(.quotaExceeded)
    case .reclaim: return .reclaim(.zoneNotFound)
    case nil: return .retryableBackoff(retryAfter: nil)
    }
}

/// The retry-after floor that one retryable failure carrying `seconds` produces; nil when the hint is unusable.
private func retryFloor(forHint seconds: Double?) -> Int64? {
    let entry = makeEntry()
    let rid = recordID(for: entry)
    return PushResults.process(
        saveResults: [rid: .failure(ScriptedFailure.retryable(seconds: seconds))],
        recordToEntryID: [rid: entry.id],
        classifyError: classifyScripted
    ).retryAfterFloorMs
}

// MARK: - PushResults.process retry-after floor

extension PushResultsProcessTests {

    // MARK: Retry-after floor

    @Test("one retryable hint of 30 s sets the floor to 30 000 ms and keeps the entry in retryIDs")
    func singleHintSetsFloor() {
        let entry = makeEntry()
        let rid = recordID(for: entry)
        let outcome = PushResults.process(
            saveResults: [rid: .failure(ScriptedFailure.retryable(seconds: 30))],
            recordToEntryID: [rid: entry.id],
            classifyError: classifyScripted
        )
        #expect(outcome.retryAfterFloorMs == 30_000)
        #expect(outcome.retryIDs == [entry.id])
    }

    @Test("with two hints the floor is the largest usable one: 10 s and 30 s give 30 000 ms")
    func largestHintWins() {
        let entryA = makeEntry()
        let entryB = makeEntry()
        let ridA = recordID(for: entryA)
        let ridB = recordID(for: entryB)
        let outcome = PushResults.process(
            saveResults: [
                ridA: .failure(ScriptedFailure.retryable(seconds: 10)),
                ridB: .failure(ScriptedFailure.retryable(seconds: 30)),
            ],
            recordToEntryID: [ridA: entryA.id, ridB: entryB.id],
            classifyError: classifyScripted
        )
        #expect(outcome.retryAfterFloorMs == 30_000)
        #expect(Set(outcome.retryIDs) == Set([entryA.id, entryB.id]))
    }

    @Test("a hint above the idle-tier interval is clamped to 300 000 ms")
    func hintAboveIdleIntervalClamped() {
        // The clamp is applied before the Int64 conversion, so 1e300 s (1e303 ms) and
        // +infinity never reach it.
        #expect(retryFloor(forHint: 1e300) == 300_000)
        #expect(retryFloor(forHint: .infinity) == 300_000)
        #expect(retryFloor(forHint: 300) == 300_000)
    }

    @Test("a hint below the idle-tier interval converts to milliseconds exactly")
    func hintBelowIdleIntervalConverted() {
        #expect(retryFloor(forHint: 30) == 30_000)
        #expect(retryFloor(forHint: 299.5) == 299_500)
    }

    @Test("NaN, zero, negative and absent hints set no floor")
    func unusableHintsGiveNoFloor() {
        #expect(retryFloor(forHint: .nan) == nil)
        #expect(retryFloor(forHint: 0) == nil)
        #expect(retryFloor(forHint: -5) == nil)
        #expect(retryFloor(forHint: nil) == nil)
    }

    @Test("a hint on a record absent from recordToEntryID sets no floor")
    func hintOnUnmappedRecordIgnored() {
        let unknownID = CKRecord.ID(recordName: "ghost")
        let outcome = PushResults.process(
            saveResults: [unknownID: .failure(ScriptedFailure.retryable(seconds: 30))],
            recordToEntryID: [:],
            classifyError: classifyScripted
        )
        #expect(outcome.retryAfterFloorMs == nil)
        #expect(outcome.retryIDs.isEmpty)
    }

    @Test("a successful batch sets no floor")
    func successSetsNoFloor() {
        let entry = makeEntry()
        let rid = recordID(for: entry)
        let outcome = PushResults.process(
            saveResults: [rid: .success(CKRecord(recordType: "Item", recordID: rid))],
            recordToEntryID: [rid: entry.id],
            classifyError: classifyScripted
        )
        #expect(outcome.retryAfterFloorMs == nil)
        #expect(outcome.confirmedIDs == [entry.id])
    }

    @Test("conflict, permanent and reclaim results set no floor")
    func nonRetryableResultsSetNoFloor() {
        let failures: [ScriptedFailure] = [.conflict, .permanent, .reclaim]
        let entries = failures.map { _ in makeEntry() }
        var saveResults: [CKRecord.ID: Result<CKRecord, Error>] = [:]
        var mapping: [CKRecord.ID: UUID] = [:]
        for (index, failure) in failures.enumerated() {
            let rid = recordID(for: entries[index])
            saveResults[rid] = .failure(failure)
            mapping[rid] = entries[index].id
        }
        let outcome = PushResults.process(
            saveResults: saveResults,
            recordToEntryID: mapping,
            classifyError: classifyScripted
        )
        #expect(outcome.retryAfterFloorMs == nil)
    }
}
