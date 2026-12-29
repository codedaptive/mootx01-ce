// PersistenceKitBackendPostgreSQLTests.swift
//
// QueueKit's PersistenceKit backend over PostgreSQL, live. `complete` raises
// `jobNotFound` when its guarded update reports no row, so the test depends on
// PostgreSQL returning the server's affected-row count (PERSISTENCEKIT_SPEC B-5).
// The unreadable-extensions scenario runs here too, so the refusal holds on
// PostgreSQL as it does on InMemory (QUEUEKIT_SPEC I-6), and so does the
// done-job purge (QUEUEKIT_SPEC B-10). Swift only: the Rust crate has no
// PostgreSQL tests, so these cases have no Rust twin.
//
// Gated on POSTGRES_TEST_URL; when it is absent each case returns early
// (still passes), so only the live log proves the cases ran.

import Foundation
import Testing
import SubstrateTypes
import PersistenceKit
import PersistenceKitPostgreSQL
@testable import QueueKit

// Tests share the live database named by POSTGRES_TEST_URL and its queuekit table.
@Suite("PersistenceKitBackend on PostgreSQL (live)", .serialized)
struct PersistenceKitBackendPostgreSQLTests {

    /// Run `body` on the shared database's `moot` schema and close the
    /// storage on every path: a PostgresNIO connection dropped unclosed traps
    /// in a debug build.
    private func withLiveBackend(
        _ body: (PersistenceKitBackend, PostgreSQLStorage) async throws -> Void
    ) async throws {
        guard let cs = ProcessInfo.processInfo.environment["POSTGRES_TEST_URL"] else { return }
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: cs, poolSize: 1)))
        do {
            try await PersistenceKitBackend.openSchema(on: storage)
            try await body(PersistenceKitBackend(storage: storage), storage)
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }

    @Test func liveDrainAvailableReturnsTheJobsItClaimed() async throws {
        try await withLiveBackend { backend, _ in
            let jobs = [UnreadableExtensionsScenario.job(1), UnreadableExtensionsScenario.job(2)]
            for job in jobs { try await backend.write(job) }
            let drained = try await backend.drainAvailable(limit: 100_000)
            #expect(drained.map(\.job.id) == jobs.map(\.id), "both claimed jobs are handed out")
            #expect(drained.map(\.job) == jobs, "payload and extensions round-trip")
            #expect(try await backend.pendingCount() == 0)
            #expect(try await backend.drainAvailable(limit: 100_000).isEmpty, "a claimed job is not handed out twice")
            // reply's guarded update reports its row, so it is not jobNotFound.
            try await backend.complete(jobs[0].id, status: .done, artifacts: [])
            #expect(try await backend.completeSession(drained[1].sessionID, status: .done) == 1)
            #expect(try await backend.completed(streamID: nil).map(\.id) == jobs.map(\.id))
            print("liveDrainAvailableReturnsTheJobsItClaimed: drained \(drained.map(\.job.id.rawValue))")
        }
    }

    @Test func liveStreamDrainReturnsTheJobsItClaimed() async throws {
        try await withLiveBackend { backend, _ in
            let mine = UnreadableExtensionsScenario.job(1)
            let other = UnreadableExtensionsScenario.job(2, stream: StreamID(rawValue: "other-stream"))
            try await backend.write(mine)
            try await backend.write(other)
            let drained = try await backend.drainAvailable(stream: UnreadableExtensionsScenario.stream, limit: 100_000)
            #expect(drained.map(\.job.id) == [mine.id])
            #expect(try await backend.pendingCount(stream: StreamID(rawValue: "other-stream")) == 1)
            print("liveStreamDrainReturnsTheJobsItClaimed: drained \(drained.map(\.job.id.rawValue))")
        }
    }

    @Test func liveDrainRetiresAClaimedJobWithUnreadableExtensions() async throws {
        try await withLiveBackend { backend, storage in
            try await UnreadableExtensionsScenario.drainRetiresTheUnreadableJob(
                backend, storage, streamScoped: false, label: "postgres drainAvailable")
        }
    }

    @Test func liveStreamDrainRetiresAClaimedJobWithUnreadableExtensions() async throws {
        try await withLiveBackend { backend, storage in
            try await UnreadableExtensionsScenario.drainRetiresTheUnreadableJob(
                backend, storage, streamScoped: true, label: "postgres drainAvailable(stream:)")
        }
    }

    /// The purge's first shared scenario on PostgreSQL: one purge removes the
    /// three done jobs submitted before the cutoff, oldest first, and keeps
    /// the two at and after it (QUEUEKIT_SPEC B-10).
    @Test func postgreSQLPurgeRemovesTheOldestDoneJobsBeforeTheCutoff() async throws {
        try await withLiveBackend { backend, _ in
            try await PurgeScenario.removesTheOldestDoneJobs(backend)
        }
    }
}
