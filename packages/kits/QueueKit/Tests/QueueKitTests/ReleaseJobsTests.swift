// ReleaseJobsTests.swift
//
// Tests for PersistenceKitBackend.releaseJobs(_:) and the QueueKit facade
// passthrough — the drainer's "not now" reply that returns named claimed jobs
// to the pending frontier.
//
// Success criteria:
//   1. the named in-flight jobs return to "new" and are claimable again, in
//      their original claim order;
//   2. jobs not named stay in flight;
//   3. a completed ("done") job is never moved back;
//   4. a repeated release is a no-op (count 0);
//   5. a release larger than one chunk moves every job;
//   6. the facade delegates to the PersistenceKit backend.

import Testing
import Foundation
import SubstrateTypes
@testable import QueueKit
import QueueKitSharedTestSupport

private let streamEncode = StreamID(rawValue: "encode")

@Suite("PersistenceKitBackend.releaseJobs")
struct ReleaseJobsTests {

    @Test("released jobs return to pending and are re-claimed in original order")
    func releasedJobsReturnInOrder() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        for seq in 1...3 { try await backend.write(numberedJob(seq)) }
        _ = try await backend.drainAvailable(stream: streamEncode, limit: 100_000)

        let released = try await backend.releaseJobs([numberedJob(3).id, numberedJob(1).id])
        #expect(released == 2)
        #expect(try await backend.pendingCount(stream: streamEncode) == 2)
        #expect(try await backend.inFlight().count == 1)

        let reclaimed = try await backend.drainAvailable(stream: streamEncode, limit: 100_000)
        #expect(reclaimed.map { $0.0.id.rawValue } == ["job-0001", "job-0003"])
    }

    @Test("a completed job is never released")
    func completedJobsAreNeverReleased() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        let j = numberedJob(1)
        try await backend.write(j)
        _ = try await backend.drainAvailable(stream: streamEncode, limit: 100_000)
        try await backend.complete(j.id, status: .done, artifacts: [])

        #expect(try await backend.releaseJobs([j.id]) == 0)
        #expect(try await backend.pendingCount(stream: streamEncode) == 0)
    }

    @Test("a repeated release is a no-op")
    func repeatedReleaseIsANoOp() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        let j = numberedJob(1)
        try await backend.write(j)
        _ = try await backend.drainAvailable(stream: streamEncode, limit: 100_000)

        #expect(try await backend.releaseJobs([j.id]) == 1)
        #expect(try await backend.releaseJobs([j.id]) == 0)
        #expect(try await backend.pendingCount(stream: streamEncode) == 1)
    }

    @Test("a release larger than one chunk moves every job")
    func largeReleaseCrossesTheChunkBoundary() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        let jobs = (1...501).map { numberedJob($0) }
        _ = try await backend.writeBatch(jobs)
        _ = try await backend.drainAvailable(stream: streamEncode, limit: 100_000)

        #expect(try await backend.releaseJobs(jobs.map(\.id)) == 501)
        #expect(try await backend.pendingCount(stream: streamEncode) == 501)
    }

    @Test("the facade delegates to the PersistenceKit backend")
    func facadeDelegates() async throws {
        let kit = QueueKit(backend: try await makeInMemoryPersistenceKitBackend())
        let j = numberedJob(1)
        try await kit.send(j)
        _ = try await kit.drain(stream: streamEncode, limit: 100_000)

        #expect(try await kit.releaseJobs([j.id]) == 1)
        #expect(try await kit.pendingCount(stream: streamEncode) == 1)
    }
}
