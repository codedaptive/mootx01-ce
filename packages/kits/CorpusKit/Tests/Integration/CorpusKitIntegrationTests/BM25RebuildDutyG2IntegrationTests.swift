import Foundation
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import Testing
@testable import CorpusKit

@Suite(.serialized) struct BM25RebuildDutyG2IntegrationTests {
    @Test(.timeLimit(.minutes(1)))
    func removingLastMountedHandleKeepsFirstDuty() async throws {
        let engineGate = DrainClaimGateStandIn()
        let corpusGate = DrainClaimGateStandIn()
        let (storage, engine) = try await BM25RebuildDutyIntegrationTests().contentEngine(gate: engineGate)
        let corpus = try await Corpus(storage: storage, models: [.deterministic], claimGate: corpusGate)
        let store = await engine.invertedIndex
        #expect(await corpus.invertedIndex === store)
        try await store.index(itemID: "a", tokens: ["red"])
        _ = try await store.topK(queryTerms: ["red"], k: 10)
        try await engine.mountIngestQueue()
        try await corpus.mountIngestQueue()
        await corpus.dropIngestQueue()
        let queue = try #require(await engine.ingestQueue)
        await store.beginWrites()
        let change = try await storage.transaction(isolation: .serializable) { txn in
            try await store.index(itemID: "a", tokens: ["red"], into: txn.rowStore)
        }
        await store.commitWrites([KeywordPostingsChange(
            itemID: change.itemID, termFrequencies: change.termFrequencies,
            length: change.length, priorTerms: ["wrong"], countsDelta: change.countsDelta)])
        #expect(await engine.keywordIndexResidency == .nonResident(.dropAwaitingRebuild))
        let deadline = ContinuousClock.now.advanced(by: .seconds(30))
        var pending = try await queue.pendingCount(stream: bm25RebuildStream)
        while pending == 0 && ContinuousClock.now < deadline {
            await Task.yield()
            pending = try await queue.pendingCount(stream: bm25RebuildStream)
        }
        #expect(pending == 1)
        if pending == 1 {
            await engineGate.open()
            try await queue.awaitDrain(stream: bm25RebuildStream)
            #expect(await engine.keywordIndexResidency == .resident)
        }
        await engine.dropIngestQueue()
        await storage.close()
    }

    @Test(.timeLimit(.minutes(1)))
    func completedRowDoesNotBlockNextDrop() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: InvertedIndexStore.schemaDeclaration)
        let queueStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        let queue = QueueKit(backend: PersistenceKitBackend(storage: queueStorage))
        let ledger = ResidentMemoryLedger(budget: .bytes(4096), physicalMemoryBytes: 8192)
        let store = InvertedIndexStore(storage: storage, residentMemoryLedger: ledger)
        try await store.index(itemID: "a", tokens: ["red"])
        _ = try await store.topK(queryTerms: ["red"], k: 10)
        for id in [JobID(rawValue: "stale-a"), JobID(rawValue: "stale-b"), bm25RebuildJobID] {
            try await queue.send(Job(id: id, streamID: bm25RebuildStream, submittedAt: .zero, payload: Data()))
            let claimed = try await queue.drain(stream: bm25RebuildStream, limit: 1)
            #expect(claimed.count == 1)
            try await queue.reply(to: id, status: .done, artifacts: [])
        }
        #expect(try await queue.completed(streamID: bm25RebuildStream).count == 3)
        let duty = BM25RebuildDuty(queue: queue, gate: nil, store: store)
        await store.setRebuildScheduler(duty)
        await store.beginWrites()
        let change = try await storage.transaction(isolation: .serializable) { txn in
            try await store.index(itemID: "a", tokens: ["red"], into: txn.rowStore)
        }
        await store.commitWrites([KeywordPostingsChange(
            itemID: change.itemID, termFrequencies: change.termFrequencies,
            length: change.length, priorTerms: ["wrong"], countsDelta: change.countsDelta)])
        await duty.stop()
        #expect(try await queue.pendingCount(stream: bm25RebuildStream) == 1)
        #expect(try await queue.completed(streamID: bm25RebuildStream).isEmpty)
        await storage.close()
        await queueStorage.close()
    }
}
