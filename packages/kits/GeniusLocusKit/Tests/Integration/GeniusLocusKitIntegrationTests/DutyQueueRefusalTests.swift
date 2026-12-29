import Foundation
import GeniusLocusKitTestSupport
import LatticeLib
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateTypes
import Testing
@testable import GeniusLocusKit

// Duty queue refusals: a refused HLC stamp and queue-table failures on enqueue and drain. Census and
// batch failures are in DutyQueueRefusalTests+*.swift; the table-drop helpers in DutyQueueRefusalTestsSupport.swift.

@Test(arguments: [
    (name: "exhausted", lastLogical: Int32.max, refused: true, pending: 0),
    (name: "one stamp left", lastLogical: Int32.max - 1, refused: false, pending: 1)
])
func enqueueDutyRefusedStampThrowsCounterExhausted(
    _ row: (name: String, lastLogical: Int32, refused: Bool, pending: Int)
) async throws {
    let (kit, handle) = try await openEstate(owner: "duty-hlc-refusal-\(row.name)")
    let now = Date(timeIntervalSince1970: 1_700_000_000)
    try await kit.setDreamingHLCForTesting(
        HLCGenerator(nodeID: 1, lastPhysical: Int64.max, lastLogical: row.lastLogical), for: handle)

    if row.refused {
        do {
            _ = try await kit.enqueueDuty(.factsBackfill, in: handle, now: now)
            Issue.record("expected counterExhausted")
        } catch GeniusLocusKitError.counterExhausted {
        }
    } else {
        #expect(try await kit.enqueueDuty(.factsBackfill, in: handle, now: now))
    }

    let (queue, hlc) = try await kit.ensureDreamingQueue(for: handle)
    #expect(try await queue.pendingCount(stream: DutyKind.factsBackfill.streamID) == row.pending)
    if row.refused {
        #expect(hlc.currentTime() == HLC(physicalTime: Int64.max, logicalCount: Int32.max, nodeID: 1))
        try await kit.setDreamingHLCForTesting(HLCGenerator(nodeID: 1), for: handle)
        #expect(try await kit.enqueueDuty(.factsBackfill, in: handle, now: now))
    }
    try await kit.close(handle)
}

@Test
func enqueueDutyReportsQueueFailure() async throws {
    let (kit, handle) = try await openEstate(owner: "duty-enqueue-failure")
    try await dropDutyQueueTable(kit: kit, handle: handle)
    await #expect(throws: GeniusLocusKitError.underlyingEstateFailure(
        reason: "duty facts-backfill: pending count: backendUnavailable(detail: \"invalid query: count: table queuekit_jobs not found\")")) {
        try await kit.enqueueDuty(.factsBackfill, in: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
    }
    try await kit.close(handle)
}

@Test
func drainDutyReportsQueueFailure() async throws {
    let (kit, handle) = try await openEstate(owner: "duty-drain-failure")
    try await dropDutyQueueTable(kit: kit, handle: handle)
    await #expect(throws: GeniusLocusKitError.underlyingEstateFailure(
        reason: "duty facts-backfill: drain: backendUnavailable(detail: \"invalid query: query: table queuekit_jobs not found\")")) {
        try await kit.drainDuty(.factsBackfill, in: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
    }
    try await kit.close(handle)
}
