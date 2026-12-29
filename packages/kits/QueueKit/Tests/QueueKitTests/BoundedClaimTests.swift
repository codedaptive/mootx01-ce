// BoundedClaimTests.swift
//
// The claim is bounded: drainAvailable(limit:) / drainAvailable(stream:limit:)
// take at most `limit` pending jobs, oldest HLC first, so a deep backlog is
// claimed in passes. A process that stops mid-backlog has claimed only the
// passes it ran; every other job is still "new".

import Testing
import Foundation
import SubstrateTypes
@testable import QueueKit
import QueueKitSharedTestSupport

@Suite("Bounded claim (drainAvailable limit)")
struct BoundedClaimTests {

    @Test func streamClaimIsBoundedAndOldestFirst() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        for i in 0..<50 {
            try await backend.write(indexedJob(i, stream: i.isMultiple(of: 2) ? "a" : "b"))
        }
        let a = StreamID(rawValue: "a")
        let first = try await backend.drainAvailable(stream: a, limit: 10)
        #expect(first.count == 10)
        #expect(first.map { $0.job.submittedAt.physicalTime }
            == (0..<10).map { 1_700_000_000_000 + Int64($0 * 2) })
        #expect(first.allSatisfy { $0.job.streamID == a })
        #expect(try await backend.pendingCount(stream: a) == 15)
        #expect(try await backend.pendingCount(stream: StreamID(rawValue: "b")) == 25)
    }

    @Test func stoppedProcessLosesAtMostOneBatch() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        _ = try await backend.writeBatch((0..<30).map { indexedJob($0) })
        let held = try await backend.drainAvailable(limit: 10)
        #expect(held.count == 10)
        #expect(try await backend.inFlightCount() == 10)
        #expect(try await backend.pendingCount() == 20)
        let reclaimed = try await backend.reclaimInFlight(stream: StreamID(rawValue: "encode"))
        #expect(reclaimed == 10)
        #expect(try await backend.pendingCount() == 30)
    }

    @Test func nonPositiveLimitClaimsNothing() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        try await backend.write(indexedJob(1))
        #expect(try await backend.drainAvailable(limit: 0).isEmpty)
        #expect(try await backend.pendingCount() == 1)
    }

    /// The filesystem backend honours the limit in HLC (file name) order.
    @Test func filesystemClaimIsBounded() async throws {
        let root = try makeQueueRoot()
        defer { try? FileManager.default.removeItem(at: root) }
        let fs = try FilesystemBackend(root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        for i in 0..<60 { try await fs.write(indexedJob(i)) }

        let first = try await fs.drainAvailable(limit: 25)
        #expect(first.count == 25)
        #expect(first.map { $0.job.submittedAt.physicalTime }
            == (0..<25).map { 1_700_000_000_000 + Int64($0) })
        #expect(try await fs.pendingCount() == 35)
        let streamPass = try await fs.drainAvailable(stream: StreamID(rawValue: "encode"), limit: 100)
        #expect(streamPass.count == 35)
        #expect(try await fs.pendingCount() == 0)
    }
}
