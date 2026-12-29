// AwaitDrainSnapshotTests.swift
//
// The await-empty latch must read the outstanding count as ONE snapshot.
//
// A drainer that takes over the encode lease reclaims a dead claimant's jobs
// (`reclaimInFlight`: "cur" → "new" in one statement). If the latch read the
// pending count and the in-flight count as two separate queries and the
// reclaim landed between them, the first read saw the jobs as "cur" (0
// pending) and the second saw them as "new" (0 in flight): the latch returned
// with every job still queued.
//
// The wrapper below forwards to a real PersistenceKitBackend and fires a real
// `reclaimInFlight` immediately after the latch's FIRST count read, which is
// that interleaving made deterministic. Nobody drains, so the correct outcome
// is a `drainTimeout` with all four jobs pending; returning normally is the
// defect.

import Testing
import Foundation
import SubstrateTypes
@testable import QueueKit
import QueueKitSharedTestSupport

private let encode = StreamID(rawValue: "encode")

/// Forwards every read to `inner`; after the first count read of any kind it
/// runs `inner.reclaimInFlight(stream: encode)` once.
private final class ReclaimAfterFirstCountBackend: QueueBackend, @unchecked Sendable {
    let inner: PersistenceKitBackend
    private let lock = NSLock()
    private var fired = false

    init(inner: PersistenceKitBackend) { self.inner = inner }

    private func afterCountRead() async throws {
        let fire: Bool = lock.withLock {
            if fired { return false }
            fired = true
            return true
        }
        if fire { _ = try await inner.reclaimInFlight(stream: encode) }
    }

    func write(_ job: Job) async throws { try await inner.write(job) }
    func drainAvailable(limit: Int) async throws -> [(job: Job, sessionID: SessionID)] {
        try await inner.drainAvailable(limit: limit)
    }
    func drainAvailable(stream: StreamID, limit: Int) async throws -> [(job: Job, sessionID: SessionID)] {
        try await inner.drainAvailable(stream: stream, limit: limit)
    }
    func watch(handler: @escaping @Sendable (Job, SessionID) async throws -> Void) async throws {}
    func complete(_ jobID: JobID, status: ObservationStatus, artifacts: [ArtifactRef]) async throws {
        try await inner.complete(jobID, status: status, artifacts: artifacts)
    }
    func inFlight() async throws -> [Job] { try await inner.inFlight() }
    func completed(streamID: StreamID?) async throws -> [Job] { try await inner.completed(streamID: streamID) }

    func pendingCount() async throws -> Int {
        let n = try await inner.pendingCount(); try await afterCountRead(); return n
    }
    func pendingCount(stream: StreamID) async throws -> Int {
        let n = try await inner.pendingCount(stream: stream); try await afterCountRead(); return n
    }
    func inFlightCount() async throws -> Int {
        let n = try await inner.inFlightCount(); try await afterCountRead(); return n
    }
    func inFlightCount(stream: StreamID) async throws -> Int {
        let n = try await inner.inFlightCount(stream: stream); try await afterCountRead(); return n
    }
    func outstandingCount() async throws -> Int {
        let n = try await inner.outstandingCount(); try await afterCountRead(); return n
    }
    func outstandingCount(stream: StreamID) async throws -> Int {
        let n = try await inner.outstandingCount(stream: stream); try await afterCountRead(); return n
    }
}

private func job(_ seq: Int, stream: StreamID) -> Job {
    Job(
        id: JobID(rawValue: String(format: "snap-%04d", seq)),
        streamID: stream,
        submittedAt: HLC(physicalTime: 1_700_000_000_000 + Int64(seq), logicalCount: 0, nodeID: 1),
        priority: 50,
        payload: Data("payload-\(seq)".utf8),
        extensions: [:])
}

@Suite("awaitDrain reads the outstanding count as one snapshot")
struct AwaitDrainSnapshotTests {

    private func killedClaimantQueue(otherStream: Bool = true) async throws -> PersistenceKitBackend {
        let backend = try await makeInMemoryPersistenceKitBackend()
        for i in 1...4 { try await backend.write(job(i, stream: encode)) }
        let claimed = try await backend.drainAvailable(stream: encode, limit: 100)
        #expect(claimed.count == 4)
        if otherStream { try await backend.write(job(5, stream: StreamID(rawValue: "dreaming"))) }
        return backend
    }

    @Test func streamLatchDoesNotReturnWhenAReclaimLandsBetweenReads() async throws {
        let inner = try await killedClaimantQueue()
        let kit = QueueKit(backend: ReclaimAfterFirstCountBackend(inner: inner))
        await #expect(throws: QueueError.self) {
            try await kit.awaitDrain(stream: encode, pollInterval: .milliseconds(10), timeout: .milliseconds(300))
        }
        // The reclaim ran: all four are pending again, none was lost.
        #expect(try await inner.pendingCount(stream: encode) == 4)
        #expect(try await inner.inFlightCount(stream: encode) == 0)
    }

    /// No other stream's pending job here: it would keep a two-read total
    /// above zero, so the latch would hold even without the one-snapshot read.
    @Test func globalLatchDoesNotReturnWhenAReclaimLandsBetweenReads() async throws {
        let inner = try await killedClaimantQueue(otherStream: false)
        let kit = QueueKit(backend: ReclaimAfterFirstCountBackend(inner: inner))
        await #expect(throws: QueueError.self) {
            try await kit.awaitDrain(pollInterval: .milliseconds(10), timeout: .milliseconds(300))
        }
        #expect(try await inner.pendingCount() == 4)
    }

    /// The single-statement count agrees with the two split counts on a
    /// quiescent mixed queue, whole and per stream.
    @Test func outstandingCountIsPendingPlusInFlight() async throws {
        let backend = try await killedClaimantQueue()
        try await backend.write(job(6, stream: encode))
        let first = try #require(try await backend.inFlight().first)
        try await backend.complete(first.id, status: .done, artifacts: [])
        // encode: 3 cur + 1 new (+1 done, not counted); dreaming: 1 new.
        #expect(try await backend.outstandingCount(stream: encode) == 4)
        #expect(try await backend.outstandingCount(stream: StreamID(rawValue: "dreaming")) == 1)
        #expect(try await backend.outstandingCount(stream: StreamID(rawValue: "unknown")) == 0)
        #expect(try await backend.outstandingCount() == 5)
        let kit = QueueKit(backend: backend)
        #expect(try await kit.outstandingCount(stream: encode) == 4)
        #expect(try await kit.outstandingCount() == 5)
    }
}
