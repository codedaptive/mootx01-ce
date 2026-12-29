// ReclaimInFlightTests.swift
//
// Tests for crash-recovery GC: PersistenceKitBackend.reclaimInFlight(stream:)
// and the QueueKit facade passthrough.
//
// Success criteria:
//   1. reclaim count: reclaimInFlight returns the exact count of cur rows reset.
//   2. state after reclaim: reclaimed rows become "new" and are claimable again.
//   3. stream isolation: reclaiming stream A does NOT affect stream B's cur rows.
//   4. empty queue: returns 0 when no cur rows exist for the stream.
//   5. facade passthrough: QueueKit.reclaimInFlight(stream:) delegates to
//      PersistenceKitBackend and returns the correct count.
//   6. done rows untouched: reclaimInFlight does not reset "done" rows.

import Testing
import Foundation
import SubstrateTypes
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Substrate primitives (SimHash, Hamming, HLC, and the rest) live in
// SubstrateTypes, SubstrateKernel, and SubstrateML. The inventory is in
// docs/engineering/HARNESS_REFERENCE.md.
// ─────────────────────────────────────────────────────────────────
import QueueKitSharedTestSupport
@testable import QueueKit

private let streamEncode = StreamID(rawValue: "encode")
private let streamDreaming = StreamID(rawValue: "dreaming")

// MARK: - PersistenceKitBackend.reclaimInFlight(stream:)

@Suite("PersistenceKitBackend.reclaimInFlight (QUEUEKIT_SPEC B-7)")
struct ReclaimInFlightTests {

    // MARK: 1. Reclaim count

    @Test("returns count of cur rows reset for the stream")
    func reclaimCountAccurate() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()

        // Write two encode jobs and one dreaming job; drain all to cur.
        let j1 = sequencedJob(stream: streamEncode, seq: 1)
        let j2 = sequencedJob(stream: streamEncode, seq: 2)
        let j3 = sequencedJob(stream: streamDreaming, seq: 3)
        try await backend.write(j1)
        try await backend.write(j2)
        try await backend.write(j3)
        _ = try await backend.drainAvailable(limit: 100_000)  // claims all three → cur

        // Reclaim only the encode stream.
        let reclaimed = try await backend.reclaimInFlight(stream: streamEncode)
        #expect(reclaimed == 2)
    }

    // MARK: 2. State after reclaim — rows become new and are re-claimable

    @Test("reclaimed rows are re-claimable from drainAvailable")
    func reclaimedRowsAreNewAndClaimable() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()

        let j = sequencedJob(stream: streamEncode, seq: 1)
        try await backend.write(j)
        _ = try await backend.drainAvailable(limit: 100_000)     // → cur

        // Nothing pending before reclaim.
        let pendingBefore = try await backend.pendingCount(stream: streamEncode)
        #expect(pendingBefore == 0)

        try await backend.reclaimInFlight(stream: streamEncode)

        // After reclaim the row is back in "new" — pendingCount sees it.
        let pendingAfter = try await backend.pendingCount(stream: streamEncode)
        #expect(pendingAfter == 1)

        // drainAvailable picks it up again.
        let claimed = try await backend.drainAvailable(stream: streamEncode, limit: 100_000)
        #expect(claimed.count == 1)
        #expect(claimed[0].0.id == j.id)
    }

    // MARK: 3. Stream isolation — reclaiming encode must not affect dreaming

    @Test("reclaiming encode stream leaves dreaming stream cur rows intact")
    func streamIsolation() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()

        let encodeJob = sequencedJob(stream: streamEncode, seq: 1)
        let dreamJob  = sequencedJob(stream: streamDreaming, seq: 2)
        try await backend.write(encodeJob)
        try await backend.write(dreamJob)
        _ = try await backend.drainAvailable(limit: 100_000)   // both → cur

        // Reclaim only encode.
        let count = try await backend.reclaimInFlight(stream: streamEncode)
        #expect(count == 1)

        // Dreaming row is still cur — not in pending.
        let dreamPending = try await backend.pendingCount(stream: streamDreaming)
        #expect(dreamPending == 0)

        // Dreaming row is still in-flight.
        let inFlight = try await backend.inFlight()
        #expect(inFlight.count == 1)
        #expect(inFlight[0].streamID == streamDreaming)
    }

    // MARK: 4. Empty queue returns 0

    @Test("returns 0 when no cur rows exist for the stream")
    func emptyQueueReturnsZero() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        let count = try await backend.reclaimInFlight(stream: streamEncode)
        #expect(count == 0)
    }

    // MARK: 5. Done rows are NOT reset by reclaimInFlight

    @Test("done rows are untouched by reclaimInFlight")
    func doneRowsUntouched() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()

        let j = sequencedJob(stream: streamEncode, seq: 1)
        try await backend.write(j)
        let claimed = try await backend.drainAvailable(limit: 100_000)
        let (claimedJob, _) = claimed[0]
        try await backend.complete(claimedJob.id, status: .done, artifacts: [])

        // One done row; zero cur rows.
        let reclaimed = try await backend.reclaimInFlight(stream: streamEncode)
        #expect(reclaimed == 0)

        // Done count is still 1.
        let done = try await backend.completed(streamID: streamEncode)
        #expect(done.count == 1)
    }
}

// MARK: - QueueKit facade passthrough

@Suite("QueueKit.reclaimInFlight facade (QUEUEKIT_SPEC B-7)")
struct QueueKitReclaimFacadeTests {

    @Test("facade delegates to PersistenceKitBackend and returns count")
    func facadeDelegatesCorrectly() async throws {
        let kit = QueueKit(backend: try await makeInMemoryPersistenceKitBackend())

        // Write two encode jobs via the facade; drain them to cur.
        for i in 0..<2 {
            let j = sequencedJob(stream: streamEncode, seq: i)
            try await kit.send(j)
        }
        _ = try await kit.drain(stream: streamEncode, limit: 100_000)

        let reclaimed = try await kit.reclaimInFlight(stream: streamEncode)
        #expect(reclaimed == 2)
    }

    @Test("facade returns 0 when backend is not PersistenceKitBackend")
    func facadeReturnsZeroForFilesystemBackend() async throws {
        // FilesystemBackend does not implement stream-scoped reclaimInFlight;
        // the facade should return 0 gracefully for that backend.
        let tmp = FileManager.default.temporaryDirectory
            .appendingPathComponent("queuekit-reclaim-fs-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: tmp) }
        let kit = try QueueKit(root: tmp, hlcGenerator: HLCGenerator(nodeID: 1))

        let count = try await kit.reclaimInFlight(stream: streamEncode)
        #expect(count == 0)
    }
}

