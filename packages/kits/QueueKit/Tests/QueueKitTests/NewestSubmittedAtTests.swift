// NewestSubmittedAtTests.swift
//
// `newestSubmittedAt(stream:)` on PersistenceKitBackend over InMemoryStorage:
// the greatest `submittedAt` among the stream's pending and in-flight jobs,
// nil when it has none, read without moving any job. And the protocol
// default, which throws `backendUnavailable` instead of answering.
// Fixtures: QueueKitTestSupport.swift.

import Testing
import Foundation
import SubstrateTypes
@testable import QueueKit
import QueueKitSharedTestSupport

private typealias F = NewestFixture

@Suite("QueueBackend newestSubmittedAt")
struct NewestSubmittedAtTests {

    @Test("answers the newest pending or in-flight stamp of the stream", arguments: NewestCase.allCases)
    func newestSubmittedAt(_ shape: NewestCase) async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        try await shape.build(backend)
        #expect(try await backend.newestSubmittedAt(stream: F.streamA) == shape.expected)
    }

    @Test("the read moves no job: counts and live ids unchanged, a drain still claims all")
    func readMovesNothing() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        try await backend.write(job("a1", F.streamA, stamp(100, 0, 1)))
        _ = try await backend.drainAvailable(stream: F.streamA, limit: 100)
        try await backend.write(job("a2", F.streamA, stamp(200, 0, 1)))
        try await backend.write(job("a3", F.streamA, stamp(300, 0, 1)))
        let liveBefore = try await backend.liveJobs(stream: F.streamA).map(\.id.rawValue)
        #expect(liveBefore == ["a2", "a3", "a1"])

        #expect(try await backend.newestSubmittedAt(stream: F.streamA) == stamp(300, 0, 1))

        #expect(try await backend.pendingCount(stream: F.streamA) == 2)
        #expect(try await backend.inFlightCount(stream: F.streamA) == 1)
        #expect(try await backend.liveJobs(stream: F.streamA).map(\.id.rawValue) == liveBefore)
        let drained = try await backend.drainAvailable(stream: F.streamA, limit: 100)
        #expect(drained.map(\.job.id.rawValue) == ["a2", "a3"])
    }

    @Test("the default body throws backendUnavailable rather than answering nil")
    func defaultThrowsBackendUnavailable() async throws {
        let backend: any QueueBackend = BareBackend()
        await #expect {
            _ = try await backend.newestSubmittedAt(stream: F.streamA)
        } throws: { error in
            guard case QueueError.backendUnavailable = error else { return false }
            return true
        }
    }

    @Test("the default release body throws backendUnavailable for a never-claimed id")
    func releaseDefaultIsBackendUnavailable() async throws {
        let backend: any QueueBackend = BareBackend()
        await #expect {
            try await backend.release(JobID(rawValue: "never-claimed"), session: SessionID.mint())
        } throws: { error in
            guard case QueueError.backendUnavailable = error else { return false }
            return true
        }
    }
}
