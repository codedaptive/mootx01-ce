// Past 150 lines: the two live-drainer lease cases (2 and 2b): a fresh lease blocks reclaim, and a killed peer's claim is reclaimed on re-entry.

import CorpusKitTestSupport
import Foundation
#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#endif
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import Synchronization
import Testing

@testable import CorpusKit

extension CrashRecoveryReclaimTests {
    // MARK: 2. Live-drainer anti-yank (negative)

    /// With a FRESH (non-stale) lease held by another drainer, a second corpus
    /// that mounts should NOT reclaim the first drainer's cur rows — that would
    /// yank a job out from under the live drainer.
    ///
    /// We simulate this by:
    ///   - writing a fresh lease file for "another-drainer",
    ///   - mounting corpus2,
    ///   - writing a "cur" row directly into the queue via PK backend,
    ///   - verifying that corpus2's drain loop does NOT reclaim the cur row
    ///     within a short observation window (the live lease blocks acquire).
    @Test("live-drainer: fresh lease prevents reclaim of another stream's cur rows")
    func liveDrainerFreshLeaseBlocksReclaim() async throws {
        let (storage, estateDir) = try await runBlockingTestWork { try makeScratchStorageWithDir() }
        defer { try? FileManager.default.removeItem(at: estateDir) }

        // Derive the queue-sibling config to build a PK backend directly.
        let siblingCfg = try storage.configuration.queueSibling(filename: "queue.sqlite")
        let queueStorage = try SQLiteStorage(configuration: siblingCfg)
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        let pkBackend = PersistenceKitBackend(storage: queueStorage)

        // Write a "cur" job directly — simulating a live drainer's in-flight job.
        let j = Job(
            id: JobID.generate(),
            streamID: StreamID(rawValue: "encode"),
            submittedAt: HLC(physicalTime: 1_000_000, logicalCount: 0, nodeID: 1),
            priority: 50,
            payload: Data("live-drainer-payload".utf8),
            extensions: [:])
        try await pkBackend.write(j)
        _ = try await pkBackend.drainAvailable(limit: 100_000)  // → cur

        // Write a FRESH lease: another "live" drainer holds encode.
        // The holder must be a LIVE process: a lease names its holder by pid
        // and a dead holder's lease is stale at once (QueueKit drain lease
        // rule). This test process is alive; its token differs from corpus2's.
        try writeFreshEncodeLease(
            in: estateDir, owner: "pid-\(ProcessInfo.processInfo.processIdentifier)-live-drainer")

        // Mount corpus2 — it must stand down because the lease is fresh.
        let corpus2 = try await Corpus(storage: storage)
        try await corpus2.mountIngestQueue()

        // A bounded negative window checks that a fresh peer lease prevents reclaim.
        try await Task.sleep(for: .milliseconds(300))

        // The cur row must still be cur — corpus2 did not reclaim it.
        let inFlight = try await pkBackend.inFlight()
        #expect(inFlight.count == 1,
            "live drainer's cur row must NOT be reclaimed when lease is fresh")
        #expect(inFlight[0].id == j.id)

        await corpus2.dropIngestQueue()
    }

    // MARK: 2b. Re-entry: a killed peer's claim is reclaimed when we take the lease back

    #if DEBUG
    /// A drainer that already held the lease (and reclaimed nothing at its first
    /// acquire) must reclaim again when it re-enters the holding state: a peer
    /// took the lease, claimed a job, and was killed. The reclaim is per entry
    /// into the holding state, not once per process.
    ///
    /// Runs on CorpusContentEngine, the same path as the accepted Rust twin. The
    /// DEBUG-only lease observer reports holding entries, reclaim runs and
    /// reclaimed jobs, so each step waits on the event that proves it.
    @Test("killed peer's claim is reclaimed when the drainer takes the lease back")
    func killedPeersClaimReclaimedOnReentry() async throws {
        let (storage, estateDir) = try await runBlockingTestWork { try makeScratchStorageWithDir() }
        defer { try? FileManager.default.removeItem(at: estateDir) }

        // Canonical content is put at the fixed instant. Nothing indexes it
        // until a drained reference job reaches the worker.
        try await storage.migrate(to: CorpusDocumentStore.schemaDeclaration)
        let store = CorpusDocumentStore(storage: storage)
        let record = try await store.put(
            "peer killed after claiming reference", id: "drawer-peer-killed", now: Self.fixedNow)
        let engine = try await CorpusContentEngine(
            storage: storage,
            configuration: try CorpusContentConfiguration(
                mode: .standalone, indexUnit: .wholeContent),
            source: store,
            models: [.deterministic])

        await engine.setDrainStandbyPause(.milliseconds(25))
        await engine.setLeaseRefreshInterval(0.1)

        // Observer first, then mount: the worker's first holding entry is observed.
        let observations = LeaseObservations()
        await engine.setDrainLeaseObserver(observations.observer)
        try await engine.mountIngestQueue()

        do {
            // Phase 1, first acquire. No lease file exists, so the worker takes the
            // lease on its first pass and reclaims nothing.
            let first = try await observations.awaitMatch(
                "first holding entry", within: .seconds(30)
            ) { $0.holdingEntries >= 1 }
            #expect(first == ContentDrainLeaseObservation(
                standbyPolls: 0, holdingEntries: 1, reclaimRuns: 1, reclaimedJobs: 0),
                "the first acquire must reclaim nothing: \(first)")

            // Phase 2, a live peer takes the lease. The worker's next lease
            // refresh sees it and stands by: that is the standby snapshot.
            let peerOwner = "pid-\(ProcessInfo.processInfo.processIdentifier)-live-peer"
            let standby = try await awaitStandbyUnderLivePeer(
                observations, in: estateDir, owner: peerOwner)
            #expect(standby.holdingEntries == 1,
                "a standing-by worker must not enter the holding state: \(standby)")

            // Phase 3, while the worker stands by, the peer claims the reference job
            // through the queue sibling and is killed with it in "cur".
            let queueStorage = try await runBlockingTestWork {
                try SQLiteStorage(configuration: storage.configuration.queueSibling(filename: "queue.sqlite"))
            }
            try await PersistenceKitBackend.openSchema(on: queueStorage)
            let peerBackend = PersistenceKitBackend(storage: queueStorage)
            let mountedQueue = try #require(await engine.ingestQueue)
            let completions = try queueTerminalEvents(mountedQueue)
            let payload = try JSONEncoder().encode(ContentIndexJob(
                change: .upsert(id: record.id, revision: record.revision, digest: record.digest),
                cursor: nil))
            try await peerBackend.write(Job(
                id: JobID.generate(),
                streamID: CorpusContentEngine.encodeStreamID,
                submittedAt: HLC(physicalTime: 1_000_000, logicalCount: 0, nodeID: 1),
                priority: 50,
                payload: payload,
                extensions: [:]))
            let claimed = try await peerBackend.drainAvailable(
                stream: CorpusContentEngine.encodeStreamID, limit: 100_000)
            #expect(claimed.count == 1,
                "the standing-by worker must not have claimed the reference job")

            // Phase 4, the peer dies. Its lease is replaced atomically with a heartbeat
            // 20 s old, past the 15 s TTL. The worker's next poll, after the standby
            // pause, takes the lease, re-enters the holding state and reclaims.
            try publishLeaseAtomically(
                in: estateDir, owner: "pid-99999-dead-drainer",
                heartbeat: Date().addingTimeInterval(-20))
            let second = try await observations.awaitMatch(
                "second holding entry", within: .seconds(40)
            ) { $0.holdingEntries >= 2 }
            #expect(second.holdingEntries == 2, "the second holding entry: \(second)")
            #expect(second.reclaimRuns == 2, "the second entry runs its own reclaim: \(second)")
            #expect(second.reclaimedJobs == 1,
                "the peer's claimed job is reclaimed on re-entry: \(second)")

            // Phase 5, entry publishes the reclaim, not the indexing. Await the
            // reclaimed job's terminal commit, then publish the resident index.
            try await awaitTerminalJobs(completions, stream: CorpusContentEngine.encodeStreamID)
            try await engine.publishVectorIndex()
            #expect(try await peerBackend.inFlight().isEmpty,
                "the reclaimed job must be settled once the drain barrier returns")
            let hits = try await engine.bm25TopK(query: "peer killed claiming reference", limit: 5)
            #expect(hits.first?.id == record.id,
                "BM25 must return the canonical ID of the reclaimed content")
        } catch {
            await engine.dropIngestQueue()
            observations.finish()
            throw error
        }
        await engine.dropIngestQueue()
        observations.finish()
    }
    #endif
}
