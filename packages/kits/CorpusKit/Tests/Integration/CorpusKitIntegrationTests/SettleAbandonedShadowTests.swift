import CorpusKitProviders
import Foundation
import PersistenceKit
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

@Suite(.scratchDirectory)
struct SettleAbandonedShadowTests {
    @Test func settleSkipsCoveredUnselectedSlot() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let settleTime = now.addingTimeInterval(3600)
        let stableID = "random-indexing-v1"
        let (storage, engine, documents) = try await stableAndYoungFixture(now: now)
        let bases = BasisStore(storage: storage)
        let stable = try #require(try await bases.load(modelID: stableID, modelVersion: "1.1.0"))
        let young = try #require(try await bases.load(modelID: "lsa-v1", modelVersion: "1.1.0"))
        let digest = CorpusContentDigest.digest(stable.basis)
        let source = try #require(try await documents.record(for: "initial-0"))
        let states = CorpusIndexStateStore(storage: storage)
        let checkpoint = try #require(try await states.state(for: "initial-0"))
        try #require(checkpoint.revision == source.revision && checkpoint.digest == source.digest)
        try #require(!checkpoint.isRemoved && checkpoint.indexVersion == CorpusContentEngine.indexVersion)
        try #require(stable.trainedChunkCount == 50 && young.trainedChunkCount == 3)
        try #require(try await CorpusProviderCoverageStore(storage: storage).coverage(for: "initial-0")[stableID] == digest)
        let vector = try #require(try await engine.vectorStore.vectors(forItemID: "initial-0")
            .first { $0.modelID == stableID && $0.vectorIndex == 0 }?.engram)
        let predicate: StoragePredicate = .and([
            .eq(Column(table: "corpus_provider_coverage", name: "content_id"), .text("initial-0")),
            .eq(Column(table: "corpus_provider_coverage", name: "model_id"), .text(stableID))
        ])
        let coverageBefore = try #require(try await storage.rowStore.query(
            table: "corpus_provider_coverage", where: predicate,
            orderBy: [], limit: nil, offset: nil).first?["updated_at"])

        _ = try await engine.indexContent(id: "initial-1", now: settleTime)

        #expect(try await states.state(for: "initial-0")?.updatedAt == settleTime)
        // random-indexing-v1 has no registered coverage bit offset.
        let coverageAfter = try #require(try await storage.rowStore.query(
            table: "corpus_provider_coverage", where: predicate,
            orderBy: [], limit: nil, offset: nil).first?["updated_at"])
        #expect(coverageAfter == coverageBefore)
        let youngCoverage = try #require(try await storage.rowStore.query(
            table: "corpus_provider_coverage", where: .and([
                .eq(Column(table: "corpus_provider_coverage", name: "content_id"), .text("initial-0")),
                .eq(Column(table: "corpus_provider_coverage", name: "model_id"), .text("lsa-v1"))
            ]), orderBy: [], limit: nil, offset: nil).first?["updated_at"])
        #expect(youngCoverage != coverageBefore)
        #expect(try await engine.vectorStore.vectors(forItemID: "initial-0")
            .first { $0.modelID == stableID && $0.vectorIndex == 0 }?.engram == vector)
        let stableAfter = try #require(try await bases.load(modelID: stableID, modelVersion: "1.1.0"))
        let youngAfter = try #require(try await bases.load(modelID: "lsa-v1", modelVersion: "1.1.0"))
        #expect(CorpusContentDigest.digest(stableAfter.basis) == digest)
        #expect(CorpusContentDigest.digest(youngAfter.basis) != CorpusContentDigest.digest(young.basis))
        await storage.close()
    }

    @Test func settleWritesRecordsIngestedIntoAnAbandonedShadow() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let stableID = "random-indexing-v1"
        let youngID = "lsa-v1"
        let (storage, engine, documents) = try await stableAndYoungFixture(now: now, interruptStable: true)
        let stable = try await CorpusContentEngine(
            standaloneOn: storage, models: [.randomIndexing(provider: RandomIndexingProvider())])
        let bases = BasisStore(storage: storage)
        let stableBefore = try #require(try await bases.load(modelID: stableID, modelVersion: "1.1.0"))
        let youngBefore = try #require(try await bases.load(modelID: youngID, modelVersion: "1.1.0"))
        let digest = CorpusContentDigest.digest(stableBefore.basis)
        let generation = try await engine.vectorStore.servingGeneration(for: stableID)
        let shadow = try #require(try await engine.vectorStore.buildingShadowGenerations()[stableID])

        // The stable-only engine cannot settle the grown young slot during this ingest.
        try await documents.put("galaxy telescope satellite orbit", id: "in-shadow", now: now)
        try #require(try await stable.indexContent(id: "in-shadow", now: now))
        try #require(try await engine.vectorStore.buildingShadowGenerations()[stableID] == shadow)
        try #require(try await CorpusProviderCoverageStore(storage: storage).coverage(for: "in-shadow")[stableID] == digest)

        try #require(try await engine.indexContent(id: "initial-0", now: now))

        let stableAfter = try #require(try await bases.load(modelID: stableID, modelVersion: "1.1.0"))
        let youngAfter = try #require(try await bases.load(modelID: youngID, modelVersion: "1.1.0"))
        #expect(CorpusContentDigest.digest(youngAfter.basis) != CorpusContentDigest.digest(youngBefore.basis))
        #expect(CorpusContentDigest.digest(stableAfter.basis) == digest)
        #expect(try await engine.vectorStore.buildingShadowGenerations().isEmpty)
        #expect(try await engine.vectorStore.vectors(forItemID: "in-shadow")
            .contains { $0.modelID == stableID && $0.vectorIndex == 0 && $0.generation == generation })
        await storage.close()
    }
}
