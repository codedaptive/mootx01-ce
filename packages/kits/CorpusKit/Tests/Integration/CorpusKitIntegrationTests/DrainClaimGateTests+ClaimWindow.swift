// Four loops need distinct fixtures: content engine, Corpus encode, Corpus import,
// and BM25 duty; keeping their claim-window tests together exceeds 150 lines.
#if DEBUG
import CorpusKitTestSupport
import Foundation
import QueueKit
import Testing
@testable import CorpusKit

extension DrainClaimGateTests {
    @Test(.scratchDirectory, .timeLimit(.minutes(1)))
    func claimWindowContentDrainRefusesBeforeClaim() async throws {
        let storage = try makeScratchStorage()
        try await migrateStandaloneProfile(storage)
        let store = CorpusDocumentStore(storage: storage)
        let gate = DrainClaimGateStandIn()
        let engine = try await CorpusContentEngine(
            storage: storage, configuration: CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
            source: store, models: [.deterministic], claimGate: gate)
        let encoded = DrainClaimEncodedIDs()
        await engine.setOnEncoded { ids, _, _ in await encoded.append(ids) }
        let sibling = try storage.configuration.queueSibling(filename: "queue.sqlite")
        let queueURL = try #require(sibling.backend.sqliteURLForShards)
        let probe = DrainLease(directory: queueURL.deletingLastPathComponent(), stream: "encode", instanceToken: "probe")
        let latch = ClaimWindowLatch(site: .contentDrain, gate: gate, observe: { probe.isHeldByOther(now: Date()) })
        do {
            try await DrainClaimGate.$claimWindowForTests.withValue({ site in await latch.close(at: site) }) {
                try await engine.mountIngestQueue()
            }
            let now = Date(timeIntervalSinceReferenceDate: 1_500_000)
            var changes: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)] = []
            for id in ["one", "two", "three"] {
                let record = try await store.put("fixture text \(id)", id: id, now: now)
                changes.append((.upsert(id: record.id, revision: record.revision, digest: record.digest), nil, now))
            }
            try await engine.enqueueChangeBatch(changes)
            _ = try #require(await gate.waitForAsks(atLeast: 1))
            latch.arm()
            await gate.open()
            let closedAt = try #require(await latch.wait())
            _ = try #require(await gate.waitForWorkerAsks(atLeast: closedAt + 2))
            let depth = try await engine.ingestQueueDepth()
            #expect(depth.pending == 3)
            #expect(depth.inFlight == 0)
            #expect(await encoded.ids.isEmpty)
            #expect(try await engine.indexedSourceIDs().isEmpty)
            #expect(latch.observed == true)
            #expect(!probe.isHeldByOther(now: Date()))
        } catch {
            await engine.dropIngestQueue()
            throw error
        }
        await engine.dropIngestQueue()
    }

    @Test(.scratchDirectory, .timeLimit(.minutes(1)))
    func claimWindowCorpusEncodeRefusesBeforeClaim() async throws {
        let storage = try makeScratchStorage()
        let gate = DrainClaimGateStandIn()
        let corpus = try await Corpus(storage: storage, models: [.deterministic], claimGate: gate)
        let encoded = DrainClaimEncodedIDs()
        await corpus.setOnEncoded { ids, _ in await encoded.append(ids) }
        let sibling = try storage.configuration.queueSibling(filename: "queue.sqlite")
        let queueURL = try #require(sibling.backend.sqliteURLForShards)
        let probe = DrainLease(directory: queueURL.deletingLastPathComponent(), stream: "encode", instanceToken: "probe")
        let latch = ClaimWindowLatch(site: .corpusEncode, gate: gate, observe: { probe.isHeldByOther(now: Date()) })
        do {
            try await DrainClaimGate.$claimWindowForTests.withValue({ site in await latch.close(at: site) }) {
                try await corpus.mountIngestQueue()
            }
            let now = Date(timeIntervalSinceReferenceDate: 1_500_000)
            for id in ["one", "two", "three"] {
                try await corpus.enqueueIngest("fixture text \(id)", sourceID: id, now: now)
            }
            _ = try #require(await gate.waitForAsks(atLeast: 1))
            latch.arm()
            await gate.open()
            let closedAt = try #require(await latch.wait())
            _ = try #require(await gate.waitForWorkerAsks(atLeast: closedAt + 2))
            let depth = try await corpus.ingestQueueDepth()
            #expect(depth.pending == 3)
            #expect(depth.inFlight == 0)
            #expect(await encoded.ids.isEmpty)
            #expect(try await corpus.indexedSourceIDs().isEmpty)
            #expect(latch.observed == true)
            #expect(!probe.isHeldByOther(now: Date()))
        } catch {
            await corpus.dropIngestQueue()
            throw error
        }
        await corpus.dropIngestQueue()
    }

    @Test(.scratchDirectory, .timeLimit(.minutes(1)))
    func claimWindowCorpusImportRefusesBeforeClaim() async throws {
        let storage = try makeScratchStorage()
        let gate = DrainClaimGateStandIn()
        let corpus = try await Corpus(storage: storage, models: [.deterministic], claimGate: gate)
        let sibling = try storage.configuration.queueSibling(filename: "queue.sqlite")
        let queueURL = try #require(sibling.backend.sqliteURLForShards)
        let probe = DrainLease(directory: queueURL.deletingLastPathComponent(), stream: "import", instanceToken: "probe")
        let latch = ClaimWindowLatch(site: .corpusImport, gate: gate, observe: { probe.isHeldByOther(now: Date()) })
        do {
            try await DrainClaimGate.$claimWindowForTests.withValue({ site in await latch.close(at: site) }) {
                try await corpus.mountIngestQueue()
            }
            let now = Date(timeIntervalSinceReferenceDate: 1_500_000)
            try await corpus.enqueueIngestBatchImport(["one", "two", "three"].map {
                (text: "fixture text \($0)", sourceID: $0, now: now)
            })
            _ = try #require(await gate.waitForAsks(atLeast: 1))
            latch.arm()
            await gate.open()
            let closedAt = try #require(await latch.wait())
            _ = try #require(await gate.waitForWorkerAsks(atLeast: closedAt + 2))
            let depth = try await corpus.importQueueDepth()
            #expect(depth.pending == 3)
            #expect(depth.inFlight == 0)
            #expect(try await corpus.indexedSourceIDs().isEmpty)
            #expect(latch.observed == true)
            #expect(!probe.isHeldByOther(now: Date()))
        } catch {
            await corpus.dropIngestQueue()
            throw error
        }
        await corpus.dropIngestQueue()
    }

    @Test(.timeLimit(.minutes(1)))
    func claimWindowBM25RebuildRefusesBeforeClaim() async throws {
        let (storage, store, _, queue, _, _) = try await BM25RebuildDutyIntegrationTests().fixture(open: false)
        let gate = DrainClaimGateStandIn(asyncSampler: {
            (try? await queue.inFlightCount(stream: bm25RebuildStream)) == 0
        })
        let latch = ClaimWindowLatch(site: .bm25Rebuild, gate: gate, trackWorker: false)
        let duty = BM25RebuildDuty(queue: queue, gate: gate, store: store)
        await store.setRebuildScheduler(duty)
        do {
            while try await queue.pendingCount(stream: bm25RebuildStream) == 0 { await Task.yield() }
            DrainClaimGate.$claimWindowForTests.withValue({ site in await latch.close(at: site) }) {
                duty.start()
            }
            _ = try #require(await gate.waitForAsks(atLeast: 1))
            latch.arm()
            await gate.open()
            let closedAt = try #require(await latch.wait())
            _ = try #require(await gate.waitForAsks(atLeast: closedAt + 1))
            let samples = await gate.asyncSamples
            try #require(samples.count > closedAt)
            // Sampling every subsequent ask catches a claim the rebuild immediately releases.
            #expect(!samples[closedAt...].contains(false))
            #expect(try await queue.pendingCount(stream: bm25RebuildStream) == 1)
            #expect(try await queue.inFlightCount(stream: bm25RebuildStream) == 0)
        } catch {
            await duty.stop()
            await storage.close()
            throw error
        }
        await duty.stop()
        await storage.close()
    }
}
#endif
