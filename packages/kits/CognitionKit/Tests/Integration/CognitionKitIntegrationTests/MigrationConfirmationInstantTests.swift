// MigrationConfirmationInstantTests.swift
// Over 150 lines: the suite of two tests plus the durable-estate helpers only they use; the small-files rule starts a new test file past 300 lines.
//
// The caller's confirmation instant reaches the encode jobs a promotion
// enqueues, by name and by id, on a durable SQLite estate.

import Testing
import Foundation
import CorpusKit
import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit
import Synchronization
@testable import CognitionKit
import CognitionKitTestSupport

@Suite("MigrationConfirmationInstantTests")
struct MigrationConfirmationInstantTests {

    // MARK: - The caller's confirmation instant reaches the promoted encode jobs

    /// Runs `body` on a durable estate with a foreign encode-drain lease. While
    /// the lease is fresh, it prevents the estate's worker from claiming jobs,
    /// leaving them on `queue.sqlite` for the observer. After `body` returns or
    /// throws, attempts to close the estate and closes the queue storage. Lease
    /// release is deferred after acquisition; storage setup precedes the close handlers.
    private func withHeldEncodeEstate<R>(
        _ body: (_ kit: GeniusLocusKit, _ handle: EstateHandle, _ observer: QueueKit) async throws -> R
    ) async throws -> R {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("migration-confirm-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }

        // Infrastructure lease time, not the caller instant under test. The estate's
        // encode workers use the wall clock: QueueCheckpointStore.acquireDrainLease
        // (QueueCheckpointStore.swift:67) and contentDrainPass
        // (CorpusContentEngine+QueueDrainWorker.swift:23,29) pass Date() to DrainLease.tryAcquire.
        // A different owner stands down while now.timeIntervalSince(heldAt) <= ttl
        // and the holder process is alive, as this test process is. The fixed 2100
        // heartbeat is fresh to workers running before then, so they do not drain
        // the jobs before observation.
        let lease = DrainLease(
            directory: dir, stream: "encode", instanceToken: "migration-confirm-observer")
        try #require(lease.tryAcquire(now: Date(timeIntervalSince1970: 4_102_444_800)))
        defer { lease.release() }

        let kit = GeniusLocusKit()
        let estateURL = dir.appendingPathComponent("estate.sqlite")
        let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: estateURL))
        // Minted from the path before SQLiteStorage creates the file, so the token proves a new database.
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: estateURL))
        let storage = try SQLiteStorage(configuration: configuration)
        let params = EstateProvisionParams(
            estateName: "Migration Confirm Estate", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
        let handle = try await kit.provision(
            newDatabase: newDatabase,
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "migration-test"),
            params: params, embeddingModels: [.deterministic], now: branchSetupNow)
        let queueConfiguration = try configuration.queueSibling(filename: "queue.sqlite")
        let queueStorage = try SQLiteStorage(configuration: queueConfiguration)
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        let observer = QueueKit(backend: PersistenceKitBackend(storage: queueStorage))

        do {
            let result = try await body(kit, handle, observer)
            try await kit.close(handle)
            await queueStorage.close()
            return result
        } catch {
            try? await kit.close(handle)
            await queueStorage.close()
            throw error
        }
    }

    /// Derives a branch of `handle` and captures one row per content string into it.
    private func branchWithRows(
        _ contents: [String], name: String, kit: GeniusLocusKit, handle: EstateHandle
    ) async throws -> any BranchHandle {
        let branch = try await NeuronKit.deriveBranch(name: name, from: handle, in: kit, now: branchSetupNow)
        for content in contents {
            _ = try await branch.capture(LocusKit.CaptureFrame(
                content: content,
                channel: .typed,
                room: "r-promoted",
                latticeAnchor: LocusKit.LatticeAnchor.udc("000"),
                addedBy: "migration-test",
                embeddingModelID: "test-v1"), now: branchSetupNow)
        }
        return branch
    }

    /// The drawer ids the parent estate recalls at `now`.
    private func parentDrawerIDs(_ kit: GeniusLocusKit, _ handle: EstateHandle, now: Date) async throws -> [String] {
        try await kit.recall(handle, LocusKit.RecallFrame(filterChain: [.unconfirmed]), now: now).map(\.id)
    }

    /// The jobs on the encode stream, read through the queue's own drain.
    private func encodeJobs(_ observer: QueueKit, expecting count: Int) async throws -> [Job] {
        let drained = try await observer.drain(stream: StreamID(rawValue: "encode"), limit: count + 1)
        #expect(drained.count == count)
        return drained.map { $0.job }
    }

    /// One job per promoted drawer, each matched to its drawer by the
    /// `contentID` it decodes to, and each stamped with the caller's instant in
    /// epoch milliseconds (not the benchmark instant, not the filed date).
    private func expectPromotedJobs(
        _ jobs: [Job], promotedIDs: [String], expectedMillis: Int64
    ) throws {
        let decoded = try jobs.map { try JSONDecoder().decode(ContentIndexJob.self, from: $0.payload) }
        #expect(Set(decoded.map(\.contentID)) == Set(promotedIDs))
        for id in promotedIDs {
            let index = try #require(decoded.firstIndex { $0.contentID == id })
            #expect(jobs[index].submittedAt.physicalTime == expectedMillis,
                    "the encode job for drawer \(id) must carry the caller's confirmation instant")
        }
    }

    // provisions and closes a durable SQLite estate
    @Test("by-name confirm stamps the caller's own instant on the promoted encode jobs")
    func byNameConfirmStampsCallerInstantOnPromotedEncodeJobs() async throws {
        // 2027-01-15T08:00:00.125Z: distinct from the unit target's benchmarkNow, with a millisecond
        // part, so a truncation to whole seconds or a substituted instant shows.
        let confirmedAt = Date(timeIntervalSince1970: 1_800_000_000.125)
        try await withHeldEncodeEstate { kit, handle, observer in
            let branch = try await branchWithRows(
                ["first promoted row", "second promoted row"],
                name: "promoted", kit: kit, handle: handle)
            let out = MigrationBenchmark.Output(
                benchmarkReports: [],
                comparisonReport: MigrationComparisonReport(
                    winnerBranchID: nil, winnerPlanName: nil,
                    rankings: [], disqualified: []),
                branchesByPlan: ["promoted": branch])
            let before = Set(try await parentDrawerIDs(kit, handle, now: confirmedAt))

            try await MigrationBenchmark().confirmPromotion(
                winnerPlanName: "promoted", output: out,
                estate: handle, kit: kit, now: confirmedAt)

            #expect(branch.status == .won)
            let promotedIDs = try await parentDrawerIDs(kit, handle, now: confirmedAt).filter { !before.contains($0) }
            #expect(promotedIDs.count == 2)
            let jobs = try await encodeJobs(observer, expecting: 2)
            try expectPromotedJobs(jobs, promotedIDs: promotedIDs, expectedMillis: 1_800_000_000_125)
        }
    }

    // provisions and closes a durable SQLite estate
    @Test("by-id confirm stamps the caller's own instant on the promoted encode jobs")
    func byIdConfirmStampsCallerInstantOnPromotedEncodeJobs() async throws {
        // 2027-01-15T08:01:40.875Z: a second distinct instant, also in milliseconds.
        let confirmedAt = Date(timeIntervalSince1970: 1_800_000_100.875)
        try await withHeldEncodeEstate { kit, handle, observer in
            let branch = try await branchWithRows(
                ["first promoted row", "second promoted row"],
                name: "promoted", kit: kit, handle: handle)
            let before = Set(try await parentDrawerIDs(kit, handle, now: confirmedAt))

            let outcomes = try await MigrationBenchmark().confirmPromotion(
                winnerBranchID: branch.branchID, discardBranchIDs: [],
                estate: handle, kit: kit, now: confirmedAt)

            #expect(outcomes.isEmpty)
            #expect(branch.status == .won)
            let promotedIDs = try await parentDrawerIDs(kit, handle, now: confirmedAt).filter { !before.contains($0) }
            #expect(promotedIDs.count == 2)
            let jobs = try await encodeJobs(observer, expecting: 2)
            try expectPromotedJobs(jobs, promotedIDs: promotedIDs, expectedMillis: 1_800_000_100_875)
        }
    }
}
