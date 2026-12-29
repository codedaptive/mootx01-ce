// Past 150 lines: one scenario test, terminal completions at constant depth leaving the barrier unarmed (2e), about 145 lines of one scripted drain.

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
    // MARK: 2e. Terminal completions at constant depth do not re-arm

    /// A zero-window barrier re-arms on work or phase ticks, or on a certified new low of the
    /// committed outstanding count (CORPUSKIT_SPEC B-31; S-267). A terminal completion alone does
    /// not re-arm it. Each terminal transaction here completes one job and flips a replacement
    /// back to new in the same transaction, so the committed outstanding count never falls.
    ///
    /// The barrier's mark is taken while the first terminal write is held, after the preparation
    /// ticks. The scripted first attempt releases that write and returns only after the second
    /// terminal write has run. Commit 1 lands inside the attempt; commit 2 may still be pending
    /// when that poll returns. Neither can lower the committed outstanding count, which the
    /// independent peer must read as two at every sample. No work or phase tick follows the mark,
    /// so the zero window must end at its first attempt, with drainTimeout.
    ///
    /// Event and post-drain waits have 30-second bounds to fail stalled setup or completion;
    /// the negative assertion uses the zero-window barrier result, not elapsed time.
    @Test("terminal completions at constant depth do not re-arm the zero-window barrier")
    func terminalCompletionsAtConstantDepthDoNotRearm() async throws {
        let dir = TestScratch.directory
            .appendingPathComponent("corpuskit-constant-depth-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }

        let estate = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await migrateStandaloneProfile(estate)
        let source = CorpusDocumentStore(storage: estate)
        let engine = try await CorpusContentEngine(
            storage: estate,
            configuration: try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
            source: source, models: [.deterministic])
        let now = Date(timeIntervalSinceReferenceDate: 1_500_000)

        let queueConfiguration = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dir.appendingPathComponent("queue.sqlite"), busyTimeout: 5.0))
        let queueFile = try SQLiteStorage(configuration: queueConfiguration)
        try await PersistenceKitBackend.openSchema(on: queueFile)
        let peerFile = try SQLiteStorage(configuration: queueConfiguration)
        try await PersistenceKitBackend.openSchema(on: peerFile)
        let peer: any QueueBackend = PersistenceKitBackend(storage: peerFile)

        // Two documents to index, and two spare jobs already done in the queue. Each terminal
        // completion flips one spare back to new inside its own transaction.
        let seed = PersistenceKitBackend(storage: queueFile)
        var changes: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)] = []
        for index in 0..<2 {
            let record = try await source.put("constant depth fixture \(index)", id: "constant-\(index)", now: now)
            let change = CorpusContentChange.upsert(id: record.id, revision: record.revision, digest: record.digest)
            changes.append((change, nil, now))
            let payload = try JSONEncoder().encode(ContentIndexJob(change: change, cursor: nil))
            try await seed.write(Job(
                id: JobID.generate(),
                streamID: CorpusContentEngine.encodeStreamID,
                submittedAt: HLC(physicalTime: 1_000_000, logicalCount: 0, nodeID: 1),
                priority: 50, payload: payload, extensions: [:]))
        }
        let spares = try await seed.drainAvailable(stream: CorpusContentEngine.encodeStreamID, limit: 2)
        for spare in spares {
            try await seed.complete(spare.job.id, status: .done, artifacts: [])
        }
        let spareIDs = Mutex<[String]>(spares.map { $0.job.id.rawValue })
        let replenish: @Sendable (any StorageTransaction) async throws -> Void = { transaction in
            let next = spareIDs.withLock { ids -> String? in ids.isEmpty ? nil : ids.removeFirst() }
            guard let next else { return }
            _ = try await transaction.rowStore.update(
                table: queueKitTableName,
                values: ["status": .text("new"), "session_id": .null],
                where: .eq(Column(table: queueKitTableName, name: "id"), .text(next)))
        }

        // The first terminal write is held before COMMIT; the second commits freely.
        let gate = BarrierCommitGate(holdingTerminals: [1])
        let realBackend = PersistenceKitBackend(
            storage: BarrierCommitStorage(inner: queueFile, gate: gate, replenish: replenish))
        let committedDepth = Mutex<[Int]>([])
        let backend = BarrierScriptedBackend(
            inner: realBackend, flags: BarrierScriptFlags()
        ) { attempt, real in
            let depth = try await peer.outstandingCount(stream: CorpusContentEngine.encodeStreamID)
            committedDepth.withLock { $0.append(depth) }
            let outstanding = try await real.outstandingCount(stream: CorpusContentEngine.encodeStreamID)
            guard attempt == 1 else { return outstanding }
            gate.release(terminal: 1)
            try await gate.awaitTerminalWritten(2)
            return outstanding
        }
        try await engine._testInstallBarrierCommitQueue(QueueKit(backend: backend), committedOn: queueFile)
        try await engine.enqueueChangeBatch(changes)

        // The drain pass runs by hand. It parks inside the first terminal completion.
        let drain = Task { () -> String? in
            do {
                _ = try await engine.drainContentPassOnce()
                return nil
            } catch {
                return String(describing: error)
            }
        }
        var barrierFailure: (any Error)?
        var attemptCount = 0
        var peerAtVerdict: Int?
        var failure: (any Error)?
        do {
            // The mark follows preparation ticks; write 1 cannot commit until the first poll releases it.
            try await gate.awaitTerminalWritten(1)
            do {
                try await engine.awaitIngestDrain(timeout: .zero)
            } catch {
                barrierFailure = error
            }
            peerAtVerdict = try await peer.outstandingCount(stream: CorpusContentEngine.encodeStreamID)
            attemptCount = await backend.attempts
        } catch {
            failure = error
        }

        // Release every hold, then join the drain pass, even after a failed expectation.
        gate.release()
        let drainError = await drain.value
        if let failure {
            await engine.dropIngestQueue()
            throw failure
        }

        let timedOut: Bool
        if case .drainTimeout? = barrierFailure as? CorpusKitError {
            timedOut = true
        } else {
            timedOut = false
        }
        #expect(timedOut,
                "the zero-window barrier must end as CorpusKitError.drainTimeout; got \(String(describing: barrierFailure))")
        #expect(attemptCount == 1,
                "no work tick or certified low follows the mark, so the barrier must not re-arm; attempts: \(attemptCount)")
        let samples = committedDepth.withLock { $0 }
        #expect(!samples.isEmpty && samples.allSatisfy { $0 == 2 },
                "the peer must read two committed outstanding jobs at every sample; samples: \(samples)")
        #expect(peerAtVerdict == 2,
                "the committed outstanding count must stay at two at the verdict; peer outstanding: \(String(describing: peerAtVerdict))")
        #expect(drainError == nil, "the drain pass must complete both jobs: \(drainError ?? "")")

        // The second pass drains the replacements that the completions enqueued.
        _ = try await engine.drainContentPassOnce()
        var postCommitError: String?
        do {
            try await engine.awaitIngestDrain(timeout: .zero)
        } catch {
            postCommitError = String(describing: error)
        }
        #expect(postCommitError == nil,
                "the barrier must succeed once the replacements have drained: \(postCommitError ?? "")")
        let depth = try await engine.ingestQueueDepth()
        #expect(depth.pending == 0 && depth.inFlight == 0,
                "the queue must read no outstanding job after the post-commit barrier")
        let hits = try await engine.bm25TopK(query: "constant depth fixture", limit: 5)
        #expect(Set(hits.map { $0.id }) == Set(["constant-0", "constant-1"]),
                "BM25 must return the canonical IDs of both documents")
        await engine.dropIngestQueue()
    }
}
