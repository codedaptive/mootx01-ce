// StreamScopedDrainTests.swift
//
// Tests for the stream-scoped drain behind recall-driven dreaming.
// Covers drainAvailable(stream:) and pendingCount(stream:) on both
// PersistenceKitBackend and FilesystemBackend, plus facade passthroughs,
// and the all-streams paths beside them.
//
// Success criteria:
//   1. Stream isolation: drain(stream:"a") claims ONLY "a" jobs, leaves
//      "b" jobs claimable by a subsequent drain(stream:"b").
//   2. pendingCount(stream:) returns the per-stream count, not the total.
//   3. All streams: drain() and pendingCount() with no stream claim and
//      count every stream's jobs.

import Testing
import Foundation
import SubstrateTypes
@testable import QueueKit
import QueueKitSharedTestSupport

// MARK: - PersistenceKitBackend stream-scoped drain

@Suite("Stream-scoped drain — PersistenceKitBackend")
struct StreamScopedDrainPKTests {

    // ── Isolation ───────────────────────────────────────────────────────────

    @Test func pkStreamIsolationDrain() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        let a1 = indexedJob(1, stream: "a")
        let a2 = indexedJob(2, stream: "a")
        let b1 = indexedJob(3, stream: "b")
        let b2 = indexedJob(4, stream: "b")

        try await backend.write(a1)
        try await backend.write(b1)
        try await backend.write(a2)
        try await backend.write(b2)

        let drainedA = try await backend.drainAvailable(stream: StreamID(rawValue: "a"), limit: 100_000)
        #expect(drainedA.count == 2, "stream-a drain must return exactly 2 jobs")
        let idsA = Set(drainedA.map { $0.job.id })
        #expect(idsA.contains(a1.id))
        #expect(idsA.contains(a2.id))
        #expect(!idsA.contains(b1.id))
        #expect(!idsA.contains(b2.id))

        let drainedB = try await backend.drainAvailable(stream: StreamID(rawValue: "b"), limit: 100_000)
        #expect(drainedB.count == 2, "stream-b drain must return exactly 2 jobs")
        let idsB = Set(drainedB.map { $0.job.id })
        #expect(idsB.contains(b1.id))
        #expect(idsB.contains(b2.id))
    }

    @Test func pkStreamIsolationPendingCount() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        try await backend.write(indexedJob(1, stream: "a"))
        try await backend.write(indexedJob(2, stream: "a"))
        try await backend.write(indexedJob(3, stream: "b"))

        #expect(try await backend.pendingCount(stream: StreamID(rawValue: "a")) == 2)
        #expect(try await backend.pendingCount(stream: StreamID(rawValue: "b")) == 1)

        _ = try await backend.drainAvailable(stream: StreamID(rawValue: "a"), limit: 100_000)
        #expect(try await backend.pendingCount(stream: StreamID(rawValue: "a")) == 0)
        #expect(try await backend.pendingCount(stream: StreamID(rawValue: "b")) == 1)
    }

    @Test func pkPendingCountIsPerStream() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        for i in 0..<3 { try await backend.write(indexedJob(i, stream: "encode")) }
        for i in 3..<7 { try await backend.write(indexedJob(i, stream: "dreaming")) }

        #expect(try await backend.pendingCount(stream: StreamID(rawValue: "encode")) == 3)
        #expect(try await backend.pendingCount(stream: StreamID(rawValue: "dreaming")) == 4)
        #expect(try await backend.pendingCount() == 7)
    }

    // ── All-streams paths ───────────────────────────────────────────────────

    @Test func pkBackCompatAllStreamsDrain() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        try await backend.write(indexedJob(1, stream: "a"))
        try await backend.write(indexedJob(2, stream: "b"))
        try await backend.write(indexedJob(3, stream: "c"))

        let all = try await backend.drainAvailable(limit: 100_000)
        #expect(all.count == 3, "all-streams drain must return all 3 jobs")
    }

    @Test func pkBackCompatPendingCount() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        try await backend.write(indexedJob(1, stream: "a"))
        try await backend.write(indexedJob(2, stream: "b"))

        #expect(try await backend.pendingCount() == 2)
        #expect(try await backend.pendingCount(stream: StreamID(rawValue: "a")) == 1)
    }

    // ── Empty streams ────────────────────────────────────────────────────────

    @Test func pkDrainEmptyStream() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        try await backend.write(indexedJob(1, stream: "other"))

        let result = try await backend.drainAvailable(stream: StreamID(rawValue: "nojobs"), limit: 100_000)
        #expect(result.isEmpty)
    }

    @Test func pkPendingCountEmptyStream() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        let count = try await backend.pendingCount(stream: StreamID(rawValue: "nojobs"))
        #expect(count == 0)
    }
}

// MARK: - FilesystemBackend stream-scoped drain

@Suite("Stream-scoped drain — FilesystemBackend")
final class StreamScopedDrainFSTests {

    let root: URL

    init() throws {
        root = try makeQueueRoot()
    }

    deinit {
        try? FileManager.default.removeItem(at: root)
    }

    // ── Isolation ───────────────────────────────────────────────────────────

    @Test func fsStreamIsolationDrain() async throws {
        let backend = try makeFilesystemBackend(root: root)
        let a1 = indexedJob(1, stream: "a")
        let a2 = indexedJob(2, stream: "a")
        let b1 = indexedJob(3, stream: "b")
        let b2 = indexedJob(4, stream: "b")

        try await backend.write(a1)
        try await backend.write(b1)
        try await backend.write(a2)
        try await backend.write(b2)

        let drainedA = try await backend.drainAvailable(stream: StreamID(rawValue: "a"), limit: 100_000)
        #expect(drainedA.count == 2, "stream-a drain must return exactly 2 jobs")
        let idsA = Set(drainedA.map { $0.job.id })
        #expect(idsA.contains(a1.id))
        #expect(idsA.contains(a2.id))
        #expect(!idsA.contains(b1.id))
        #expect(!idsA.contains(b2.id))

        let drainedB = try await backend.drainAvailable(stream: StreamID(rawValue: "b"), limit: 100_000)
        #expect(drainedB.count == 2, "stream-b drain must return exactly 2 jobs")
        let idsB = Set(drainedB.map { $0.job.id })
        #expect(idsB.contains(b1.id))
        #expect(idsB.contains(b2.id))
    }

    @Test func fsStreamIsolationPendingCount() async throws {
        let backend = try makeFilesystemBackend(root: root)
        try await backend.write(indexedJob(1, stream: "encode"))
        try await backend.write(indexedJob(2, stream: "encode"))
        try await backend.write(indexedJob(3, stream: "dreaming"))

        #expect(try await backend.pendingCount(stream: StreamID(rawValue: "encode")) == 2)
        #expect(try await backend.pendingCount(stream: StreamID(rawValue: "dreaming")) == 1)

        _ = try await backend.drainAvailable(stream: StreamID(rawValue: "encode"), limit: 100_000)
        #expect(try await backend.pendingCount(stream: StreamID(rawValue: "encode")) == 0)
        #expect(try await backend.pendingCount(stream: StreamID(rawValue: "dreaming")) == 1)
    }

    // ── All-streams paths ───────────────────────────────────────────────────

    @Test func fsBackCompatAllStreamsDrain() async throws {
        let backend = try makeFilesystemBackend(root: root)
        try await backend.write(indexedJob(1, stream: "a"))
        try await backend.write(indexedJob(2, stream: "b"))

        let all = try await backend.drainAvailable(limit: 100_000)
        #expect(all.count == 2)
    }
}

// MARK: - QueueKit facade stream-scoped passthroughs

@Suite("Stream-scoped drain — QueueKit facade")
struct StreamScopedDrainFacadeTests {

    func makeKit() async throws -> QueueKit {
        QueueKit(backend: try await makeInMemoryPersistenceKitBackend())
    }

    @Test func facadeDrainStreamPassthrough() async throws {
        let kit = try await makeKit()
        try await kit.send(indexedJob(1, stream: "encode"))
        try await kit.send(indexedJob(2, stream: "dreaming"))

        let encoded = try await kit.drain(stream: StreamID(rawValue: "encode"), limit: 100_000)
        #expect(encoded.count == 1)
        #expect(encoded[0].job.streamID.rawValue == "encode")

        // "dreaming" job is still pending.
        #expect(try await kit.pendingCount() == 1)
    }

    @Test func facadePendingCountStreamPassthrough() async throws {
        let kit = try await makeKit()
        try await kit.send(indexedJob(1, stream: "encode"))
        try await kit.send(indexedJob(2, stream: "encode"))
        try await kit.send(indexedJob(3, stream: "dreaming"))

        #expect(try await kit.pendingCount(stream: StreamID(rawValue: "encode")) == 2)
        #expect(try await kit.pendingCount(stream: StreamID(rawValue: "dreaming")) == 1)
    }
}
