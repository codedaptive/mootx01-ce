import Foundation
import PersistenceKit
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

@Suite(.scratchDirectory)
struct SettleYoungSlotsOnlyTests {
    @Test(arguments: [false, true]) func settleRetrainsOnlyYoungGrownSlots(interruptStable: Bool) async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let stableID = "random-indexing-v1"
        let youngID = "lsa-v1"
        let (storage, engine, documents) = try await stableAndYoungFixture(now: now, interruptStable: interruptStable)
        let store = BasisStore(storage: storage)
        let stableBefore = try #require(try await store.load(modelID: stableID, modelVersion: "1.1.0"))
        let youngBefore = try #require(try await store.load(modelID: youngID, modelVersion: "1.1.0"))
        let stableGeneration = try await engine.vectorStore.servingGeneration(for: stableID)
        let youngGeneration = try await engine.vectorStore.servingGeneration(for: youngID)
        try #require(stableBefore.trainedChunkCount == 50)
        try #require(youngBefore.trainedChunkCount == 3)

        try await documents.put("galaxy telescope satellite orbit new vocabulary", id: "new", now: now)
        try #require(try await engine.indexContent(id: "new", now: now))

        let stableAfter = try #require(try await store.load(modelID: stableID, modelVersion: "1.1.0"))
        let youngAfter = try #require(try await store.load(modelID: youngID, modelVersion: "1.1.0"))
        #expect(CorpusContentDigest.digest(youngAfter.basis) != CorpusContentDigest.digest(youngBefore.basis))
        #expect(youngAfter.trainedChunkCount == 51)
        #expect(try await engine.vectorStore.servingGeneration(for: youngID) == youngGeneration + 1)
        #expect(CorpusContentDigest.digest(stableAfter.basis) == CorpusContentDigest.digest(stableBefore.basis))
        #expect(stableAfter.trainedChunkCount == stableBefore.trainedChunkCount)
        #expect(try await engine.vectorStore.servingGeneration(for: stableID) == stableGeneration)
        let shadows = try await engine.vectorStore.buildingShadowGenerations()
        #expect(shadows[stableID] == nil && shadows[youngID] == nil)
        await storage.close()
    }

    @Test func settleRewritesEverySlotForARecordBehindItsSource() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let stableID = "random-indexing-v1"
        let (storage, engine, documents) = try await stableAndYoungFixture(now: now)
        let basisStore = BasisStore(storage: storage)
        let beforeBasis = try #require(try await basisStore.load(modelID: stableID, modelVersion: "1.1.0"))
        let generation = try await engine.vectorStore.servingGeneration(for: stableID)
        let before = try #require(try await engine.vectorStore.vectors(forItemID: "initial-0")
            .first { $0.modelID == stableID && $0.vectorIndex == 0 }?.engram)
        let text = "galaxy telescope satellite orbit comet nebula"
        let edited = try await documents.put(text, id: "initial-0", now: now)
        try #require(try await CorpusIndexStateStore(storage: storage).state(for: "initial-0")?.revision != edited.revision)

        _ = try await engine.indexContent(id: "initial-1", now: now)

        let afterBasis = try #require(try await basisStore.load(modelID: stableID, modelVersion: "1.1.0"))
        let after = try #require(try await engine.vectorStore.vectors(forItemID: "initial-0")
            .first { $0.modelID == stableID && $0.vectorIndex == 0 }?.engram)
        #expect(CorpusContentDigest.digest(afterBasis.basis) == CorpusContentDigest.digest(beforeBasis.basis))
        #expect(try await engine.vectorStore.servingGeneration(for: stableID) == generation)
        #expect(after != before, "the stable serving vector must reflect the edited source")
        #expect(try await CorpusIndexStateStore(storage: storage).state(for: "initial-0")?.revision == edited.revision)
        try await documents.put(text, id: "copy", now: now)
        try #require(try await engine.indexContent(id: "copy", now: now))
        let copy = try #require(try await engine.vectorStore.vectors(forItemID: "copy")
            .first { $0.modelID == stableID && $0.vectorIndex == 0 }?.engram)
        #expect(after == copy, "the edited record and a newly indexed copy must have the same stable vector")
        await storage.close()
    }

    @Test func settleWritesUnselectedSlotMissingItsVector() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let stableID = "random-indexing-v1"
        let youngID = "lsa-v1"
        let (storage, _, documents) = try await stableAndYoungFixture(now: now)
        let engine = try await openAttachedBoth(storage, source: documents)
        let bases = BasisStore(storage: storage)
        let coverage = CorpusProviderCoverageStore(storage: storage)
        let stableBefore = try #require(try await bases.load(modelID: stableID, modelVersion: "1.1.0"))
        let youngBefore = try #require(try await bases.load(modelID: youngID, modelVersion: "1.1.0"))
        let digest = CorpusContentDigest.digest(stableBefore.basis)
        let stableGeneration = try await engine.vectorStore.servingGeneration(for: stableID)
        let youngGeneration = try await engine.vectorStore.servingGeneration(for: youngID)
        let record = try await documents.put("galaxy telescope satellite orbit", id: "uncovered", now: now)
        try #require(try await engine.indexContentStructuralBatch(ids: ["uncovered"], now: now) == 1)
        try #require(try await CorpusIndexStateStore(storage: storage).state(for: "uncovered")?.revision == record.revision)
        try #require(try await coverage.coverage(for: "uncovered")[stableID] == nil)
        try #require(try await engine.vectorStore.vectors(forItemID: "uncovered")
            .allSatisfy { $0.modelID != stableID })

        try #require(try await engine.indexContent(id: "initial-0", now: now))

        let stableAfter = try #require(try await bases.load(modelID: stableID, modelVersion: "1.1.0"))
        let youngAfter = try #require(try await bases.load(modelID: youngID, modelVersion: "1.1.0"))
        #expect(CorpusContentDigest.digest(stableAfter.basis) == digest)
        #expect(try await engine.vectorStore.servingGeneration(for: stableID) == stableGeneration)
        #expect(CorpusContentDigest.digest(youngAfter.basis) != CorpusContentDigest.digest(youngBefore.basis))
        #expect(youngAfter.trainedChunkCount == 51)
        #expect(try await engine.vectorStore.servingGeneration(for: youngID) == youngGeneration + 1)
        #expect(try await coverage.coverage(for: "uncovered")[stableID] == digest)
        #expect(try await coverage.coveredContentIDs(modelID: stableID, basisDigest: digest).contains("uncovered"))
        #expect(try await engine.vectorStore.vectors(forItemID: "uncovered")
            .contains { $0.modelID == stableID && $0.vectorIndex == 0 && $0.generation == stableGeneration })
        await storage.close()
    }

    #if CORPUSKIT_STANDALONE_PASSAGES
    @Test func passageSettleLeavesUnselectedUntrainedSlotAlone() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let (storage, engine, _) = try await grownYoungWithUntrainedFixture(
            now: now, indexUnit: .tokenWindows(windowTokens: 4, overlapTokens: 1))
        let bases = BasisStore(storage: storage)
        let youngBefore = try #require(try await bases.load(modelID: "random-indexing-v1", modelVersion: "1.1.0"))
        let generation = try await engine.vectorStore.servingGeneration(for: "random-indexing-v1")
        _ = try await engine.indexContent(id: "initial-0", now: now)
        let youngAfter = try #require(try await bases.load(modelID: "random-indexing-v1", modelVersion: "1.1.0"))
        #expect(youngAfter.trainedChunkCount == 4)
        #expect(CorpusContentDigest.digest(youngAfter.basis) != CorpusContentDigest.digest(youngBefore.basis))
        #expect(try await engine.vectorStore.servingGeneration(for: "random-indexing-v1") == generation + 1)
        #expect(try await bases.load(modelID: "lsa-v1", modelVersion: "1.1.0") == nil)
        #expect(try await bases.trainedChunkCount(modelID: "lsa-v1", modelVersion: "1.1.0") == nil)
        let rows = try await storage.rowStore.query(
            table: "vectors", where: .eq(Column(table: "vectors", name: "model_id"), .text("lsa-v1")),
            orderBy: [], limit: nil, offset: nil)
        #expect(rows.isEmpty)
        await storage.close()
    }
    #endif
}
