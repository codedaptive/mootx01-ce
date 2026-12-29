import Foundation
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension DrainClaimGateTests {
    @Test(.scratchDirectory)
    func searchDuringBatchStopsSettleAfterGateCloses() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let gate = DrainClaimGateStandIn()
        let (storage, engine, documents) = try await makeDrainSettleFixture(gate: gate, now: now)
        let basisCommits = storage.observer.observe(table: "corpus_provider_basis_meta", events: [.insert, .update])
        let basis = BasisStore(storage: storage)
        let settle = DrainClaimEncodedIDs()
        let search = DrainClaimEncodedIDs()
        await engine._setBeforeSettleGate { await settle.append(["settle"]) }
        await engine.setOnEncoded { _, _, _ in
            _ = await gate.close()
            if let hits = try? await engine.recall("harbour", now: now), hits.contains(where: { $0.id == "a" }) {
                await search.append(["search"])
            }
        }
        try await engine.mountIngestQueue()
        _ = try #require(await gate.waitForAsks(atLeast: 1))
        try await enqueueDrainSettleGrowth(engine, documents, now: now)
        #expect(try await engine.ingestQueueDepth().pending == 3)
        #expect(try await basis.trainedChunkCount(modelID: "random-indexing-v1", modelVersion: "1.1.0") == 3)
        await gate.open()
        #expect(await search.waitFor(["search"]) != nil)
        try await engine.awaitIngestDrain()
        let depth = try await engine.ingestQueueDepth()
        #expect(depth.pending == 0 && depth.inFlight == 0)
        #expect(await settle.ids.isEmpty)
        #expect(try await basis.trainedChunkCount(modelID: "random-indexing-v1", modelVersion: "1.1.0") == 3)
        await gate.open()
        #expect(await settle.waitFor(["settle"]) != nil)
        #expect(try await waitForTrainedChunkCount(6, in: basis, after: basisCommits))
        await engine.setOnEncoded(nil)
        await engine.dropIngestQueue()
        await storage.close()
    }

#if DEBUG
    @Test(.scratchDirectory)
    func heldGateStopsTheWorkerPassAndItsSettle() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let gate = DrainClaimGateStandIn()
        let (storage, engine, documents) = try await makeDrainSettleFixture(gate: gate, now: now)
        let settle = DrainClaimEncodedIDs()
        await engine._setBeforeSettleGate { await settle.append(["settle"]) }
        await engine.setDrainLeaseObserver { _ in
            gate.identifyCurrentWorker()
            gate.refuseOnFirstObservation()
        }
        try await engine.mountIngestQueue()
        await gate.open()
        _ = try #require(await gate.waitForWorkerAsks(atLeast: 1))
        try await enqueueDrainSettleGrowth(engine, documents, now: now)
        let asks = await gate.workerAsks
        _ = try #require(await gate.waitForWorkerAsks(atLeast: asks + 3))
        #expect(try await engine.ingestQueueDepth().pending == 3)
        #expect(await settle.ids.isEmpty)
        #expect(try await BasisStore(storage: storage).trainedChunkCount(
            modelID: "random-indexing-v1", modelVersion: "1.1.0") == 3)
        await gate.open()
        #expect(await settle.waitFor(["settle"]) != nil)
        try await engine.awaitIngestDrain()
        await engine.dropIngestQueue()
        await storage.close()
    }
#endif

    @Test(.scratchDirectory)
    func explicitDrainSettlesWithGateClosed() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let gate = DrainClaimGateStandIn()
        let (storage, engine, documents) = try await makeDrainSettleFixture(gate: gate, now: now)
        try await engine.mountIngestQueue()
        _ = try #require(await gate.waitForAsks(atLeast: 1))
        try await enqueueDrainSettleGrowth(engine, documents, now: now)
        #expect(try await engine.drainContentQueueOnce() == 3)
        #expect(try await BasisStore(storage: storage).trainedChunkCount(
            modelID: "random-indexing-v1", modelVersion: "1.1.0") == 6)
        let depth = try await engine.ingestQueueDepth()
        #expect(depth.pending == 0 && depth.inFlight == 0)
        await engine.dropIngestQueue()
        await storage.close()
    }

    @Test(.scratchDirectory)
    func searchDuringSettleStopsTheNextWorkerClaim() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let gate = DrainClaimGateStandIn()
        let (storage, engine, documents) = try await makeDrainSettleFixture(gate: gate, now: now)
        let settle = SettleGateHook()
        let entered = DrainClaimEncodedIDs()
        await engine._setBeforeSettleGate {
            await entered.append(["settle"])
            await settle.hook()
        }
        try await engine.mountIngestQueue()
        _ = try #require(await gate.waitForAsks(atLeast: 1))
        try await enqueueDrainSettleGrowth(engine, documents, now: now)
        await gate.open()
        guard await entered.waitFor(["settle"]) != nil else {
            Issue.record("settle did not start")
            await settle.release()
            await engine.dropIngestQueue()
            await storage.close()
            return
        }
        #expect(await settle.waitForEntryOrFinish())
        let sibling = try storage.configuration.queueSibling(filename: "queue.sqlite")
        let queueURL = try #require(sibling.backend.sqliteURLForShards)
        let probe = DrainLease(directory: queueURL.deletingLastPathComponent(), stream: "encode", instanceToken: "probe")
        let leaseInstant = Date()
        #expect(probe.isHeldByOther(now: leaseInstant))
        let asks = await gate.close()
        let record = try await documents.put("another document after the batch", id: "g", now: now)
        try await engine.enqueueChange(
            .upsert(id: record.id, revision: record.revision, digest: record.digest), cursor: nil, writeInstant: now)
        let search = try await engine.recall("harbour", now: now)
        #expect(search.contains(where: { $0.id == "a" }))
        await settle.release()
        let deadline = ContinuousClock.now.advanced(by: .seconds(30))
        var depth = try await engine.ingestQueueDepth()
        while depth.inFlight != 0 && ContinuousClock.now < deadline {
            await Task.yield()
            depth = try await engine.ingestQueueDepth()
        }
        #expect(depth.inFlight == 0)
        _ = try #require(await gate.waitForAsks(atLeast: asks + 1))
        while probe.isHeldByOther(now: leaseInstant) && ContinuousClock.now < deadline {
            await Task.yield()
        }
        #expect(!probe.isHeldByOther(now: leaseInstant))
        depth = try await engine.ingestQueueDepth()
        #expect(depth.pending == 1 && depth.inFlight == 0)
        await gate.open()
        try await engine.awaitIngestDrain()
        await engine.dropIngestQueue()
        await storage.close()
    }
}
