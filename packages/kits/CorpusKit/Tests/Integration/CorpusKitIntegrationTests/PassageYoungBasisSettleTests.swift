#if CORPUSKIT_STANDALONE_PASSAGES
import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SynapseKit
import Testing
@testable import CorpusKit

private extension CorpusContentEngine {
    func installYoungBasisTestQueue(_ queue: QueueKit) {
        ingestQueue = queue
    }
}

private actor EncodedIDsSink {
    private(set) var ids: [String] = []

    func record(_ ids: [String]) {
        self.ids.append(contentsOf: ids)
    }
}

@Suite struct PassageYoungBasisSettleTests {
    private let now = Date(timeIntervalSince1970: 1_700_000_000)
    private let laneOne = VectorRepresentationKey(
        modelID: "random-indexing-v1", modelVersion: "1.1.0", vectorIndex: 1)
    private var floatRows: StoragePredicate {
        .and([
            .eq(Column(table: "vectors", name: "model_id"), .text("random-indexing-v1")),
            .eq(Column(table: "vectors", name: "vector_index"), .int(1))
        ])
    }

    private func fixture() async throws -> (CorpusContentEngine, CorpusDocumentStore, InMemoryStorage, QueueKit) {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let engine = try await CorpusContentEngine(
            standaloneOn: storage, indexUnit: .tokenWindows(windowTokens: 4, overlapTokens: 1),
            models: [.default, .randomIndexing(provider: RandomIndexingProvider())])
        let documents = CorpusDocumentStore(storage: storage)
        try await documents.put("harbour ferry lantern tide anchor vessel quay water", id: "a", now: now)
        try await documents.put("copper forest mountain trail river valley meadow sky", id: "b", now: now)
        try await engine.reindex(now: now)
        try #require(try await BasisStore(storage: storage).trainedChunkCount(
            modelID: "random-indexing-v1", modelVersion: "1.1.0") == 2)
        try #require(try await engine.indexedContentIDs().count == 2)
        try #require(try await engine.coveredCount(modelID: "random-indexing-v1") == 2)

        let queueStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        let queue = QueueKit(backend: PersistenceKitBackend(storage: queueStorage))
        // Installing the queue before enqueue avoids mounting a worker, so nothing races the one-shot drain.
        await engine.installYoungBasisTestQueue(queue)
        return (engine, documents, storage, queue)
    }

    private func enqueueAndAssertSettled(
        _ engine: CorpusContentEngine, _ documents: CorpusDocumentStore, _ queue: QueueKit
    ) async throws {
        let sink = EncodedIDsSink()
        await engine.setOnEncoded { ids, _, _ in await sink.record(ids) }
        let record = try await documents.put(
            "silver orchard blossoms garden meadow sunshine petals birds", id: "c", now: now)
        try await engine.enqueueChange(
            .upsert(id: record.id, revision: record.revision, digest: record.digest),
            cursor: nil, writeInstant: now)
        let outcome: Result<Int, any Error>
        do { outcome = .success(try await engine.drainContentQueueOnce()) }
        catch { outcome = .failure(error) }
        #expect((try? outcome.get()) == 1, "drain must succeed and reply: \(outcome)")
        #expect(try await queue.completed(streamID: CorpusContentEngine.encodeStreamID).count == 1)
        #expect(await sink.ids.contains("c"))
    }

    /// SPEC I-21; twin: passage_drain_settles_young_basis, including completed-job and encoded-ID checks.
    /// A passage drain settles the young basis through the reindex pass and replies.
    @Test func passageDrainSettlesYoungBasisAndReplies() async throws {
        let (engine, documents, storage, queue) = try await fixture()
        try await enqueueAndAssertSettled(engine, documents, queue)
        let depth = try await engine.ingestQueueDepth()
        #expect(depth.pending == 0 && depth.inFlight == 0)
        #expect(try await BasisStore(storage: storage).trainedChunkCount(
            modelID: "random-indexing-v1", modelVersion: "1.1.0") == 3)
        #expect(try await engine.coveredCount(modelID: "random-indexing-v1") == 3)
        let passages = try await storage.rowStore.query(
            table: "corpus_passages",
            where: .eq(Column(table: "corpus_passages", name: "content_id"), .text("c")))
        #expect(passages.count == 3)
    }

    /// SPEC I-21; GENIUSLOCUSKIT_SPEC I-26; twin: released_estate_passage_settle_takes_no_lane_one_claim_or_row,
    /// including completed-job and encoded-ID checks.
    @Test func releasedEstatePassageSettleTakesNoLaneOneClaimOrRow() async throws {
        let (engine, documents, storage, queue) = try await fixture()
        let claims = VectorRepresentationClaims(storage: storage)
        try #require(try await claims.claims(consumer: "corpus").contains(laneOne))
        try #require(try await !storage.rowStore.query(
            table: "vectors", where: floatRows, orderBy: [], limit: nil, offset: nil).isEmpty)
        try await claims.releaseClaim(consumer: "corpus", key: laneOne)
        _ = try await storage.rowStore.delete(table: "vectors", where: floatRows)
        try await enqueueAndAssertSettled(engine, documents, queue)
        let depth = try await engine.ingestQueueDepth()
        #expect(depth.pending == 0 && depth.inFlight == 0)
        #expect(try await BasisStore(storage: storage).trainedChunkCount(
            modelID: "random-indexing-v1", modelVersion: "1.1.0") == 3)
        #expect(try await !claims.claims(consumer: "corpus").contains(laneOne))
        #expect(try await storage.rowStore.query(
            table: "vectors", where: floatRows, orderBy: [], limit: nil, offset: nil).isEmpty)
    }
}
#endif
