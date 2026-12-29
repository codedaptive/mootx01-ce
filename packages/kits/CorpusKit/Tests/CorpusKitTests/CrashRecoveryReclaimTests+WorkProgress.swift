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
    // MARK: 2g. Work progress restarts the committed low-water baseline

    /// A work-progress restart begins a new attempt, and the committed low-water baseline lives
    /// for one attempt (CORPUSKIT_SPEC B-31; S-267). The Rust twin is
    /// `work_progress_restart_rebases_committed_depth`.
    ///
    /// Five jobs are committed before the wait, so the first committed reading sets the old low
    /// at five. Poll 1 grows the queue by fifteen (committed depth twenty), then runs real
    /// indexing whose terminal reply fails on a non-busy error. Those indexing ticks are work
    /// progress, so the expired zero window starts a new work-progress attempt with a baseline
    /// of twenty. Poll 2 commits one terminal through the real backend (depth nineteen) with
    /// no engine work. That is a new low against the restart baseline, though it sits above
    /// the old low of five, so it re-arms the same attempt's window. Poll 3 reads nineteen
    /// with no new low and no new work, so the wait ends as drainTimeout.
    ///
    /// The independent peer reads committed depth at each scripted poll and at the verdict.
    /// Poll 1 runs the real pass inside the wait. The script adds no sleeps; the engine retains
    /// its polling cadence. The negative assertion uses the zero-window barrier result.
    @Test("work progress restarts the committed low-water baseline")
    func workProgressRestartRebasesCommittedDepth() async throws {
        let dir = TestScratch.directory
            .appendingPathComponent("corpuskit-work-restart-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }

        // Estate in memory. The queue is a real SQLite file, opened below.
        let estate = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await migrateStandaloneProfile(estate)
        let source = CorpusDocumentStore(storage: estate)
        let now = Date(timeIntervalSinceReferenceDate: 1_500_000)
        var initialChanges: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)] = []
        var growthChanges: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)] = []
        for index in 0..<20 {
            let record = try await source.put(
                "work restart fixture \(index)", id: "restart-\(index)", now: now)
            let change: CorpusContentChange = .upsert(id: record.id, revision: record.revision, digest: record.digest)
            if index < 5 {
                initialChanges.append((change, nil, now))
            } else {
                growthChanges.append((change, nil, now))
            }
        }
        let initialBatch = initialChanges
        let growthBatch = growthChanges
        let engine = try await CorpusContentEngine(
            storage: estate,
            configuration: try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
            source: source, models: [.deterministic])

        let queueConfiguration = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dir.appendingPathComponent("queue.sqlite"), busyTimeout: 5.0))
        let queueFile = try SQLiteStorage(configuration: queueConfiguration)
        try await PersistenceKitBackend.openSchema(on: queueFile)
        let peerFile = try SQLiteStorage(configuration: queueConfiguration)
        try await PersistenceKitBackend.openSchema(on: peerFile)
        let peer = PersistenceKitBackend(storage: peerFile)
        let stream = CorpusContentEngine.encodeStreamID

        let flags = BarrierScriptFlags()
        let passFailures = Mutex<[String]>([])
        let depthSamples = Mutex<[Int]>([])
        let backend = BarrierScriptedBackend(
            inner: PersistenceKitBackend(storage: queueFile), flags: flags
        ) { attempt, real in
            if attempt == 1 {
                // Grow the queue by fifteen, then run real indexing whose terminal reply fails
                // on a non-busy error. The claimed jobs stay claimed, so the depth stays twenty.
                try await engine.enqueueChangeBatch(growthBatch)
                flags.failReply.withLock { $0 = true }
                do {
                    _ = try await engine.drainContentPassOnce()
                } catch {
                    passFailures.withLock { $0.append(String(describing: error)) }
                }
                flags.failReply.withLock { $0 = false }
            } else if attempt == 2 {
                // Commit one terminal through the real backend. No engine work runs.
                if let job = try await real.inFlight().first {
                    _ = try await real.completeBatch([(jobID: job.id, status: .done)])
                }
            }
            let independent = try await peer.outstandingCount(stream: stream)
            depthSamples.withLock { $0.append(independent) }
            return try await real.outstandingCount(stream: stream)
        }
        try await engine._testInstallBarrierCommitQueue(QueueKit(backend: backend), committedOn: queueFile)
        try await engine.enqueueChangeBatch(initialBatch)

        var barrierFailure: (any Error)?
        do {
            try await engine.awaitIngestDrain(timeout: .zero)
        } catch {
            barrierFailure = error
        }
        let attemptCount = await backend.attempts
        let peerAtVerdict = try await peer.outstandingCount(stream: stream)

        let timedOut: Bool
        if case .drainTimeout? = barrierFailure as? CorpusKitError {
            timedOut = true
        } else {
            timedOut = false
        }
        #expect(timedOut,
                "the zero-window barrier must end as CorpusKitError.drainTimeout once the re-armed attempt makes no progress; got \(String(describing: barrierFailure))")
        #expect(attemptCount == 3,
                "the committed decrease from twenty to nineteen must re-arm the window after the work restart, so the wait runs a third attempt before its timeout; attempts: \(attemptCount)")
        let samples = depthSamples.withLock { $0 }
        #expect(samples == [20, 19, 19],
                "the independent peer must read twenty, then nineteen after the commit, then nineteen; samples: \(samples)")
        #expect(peerAtVerdict == 19,
                "the independent peer must read nineteen outstanding when the barrier returns; got \(peerAtVerdict)")
        let failures = passFailures.withLock { $0 }
        #expect(failures.count == 1 && failures[0].contains("synthetic terminal reply failure"),
                "attempt 1's pass must fail on its non-busy terminal reply; failures: \(failures)")
        await engine.dropIngestQueue()
    }
}
