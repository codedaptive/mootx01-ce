// HybridRecallConfiguration defaults, custom initialization and mutation.

import Testing
@testable import CorpusKit
import CorpusKitTestSupport
import EngramLib
import Foundation
import SubstrateTypes
import SynapseKit

@Suite("HybridRecallConfiguration")
struct HybridRecallTests {

    /// SPEC B-4, C-5; Rust twin `hybrid_recall_tests.rs` case-insensitive fusion row.
    @Test(.scratchDirectory) func mixedCaseUUIDsFuseBothRecallLanes() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            try await storage.open(schema: VectorStore.schemaDeclaration)
            try await storage.open(schema: BundleStore.schemaDeclaration)
            try await storage.migrate(to: CorpusErasureStore.schemaDeclaration)
            try await storage.migrate(to: InvertedIndexStore.schemaDeclaration)
            let vectors = try VectorStore.shared(for: storage)
            let bundles = BundleStore(storage: storage)
            let index = try await InvertedIndexStore.openForStorage(storage: storage)
            try await index.open()
            let now = Date(timeIntervalSinceReferenceDate: 1_000_000)
            let id = try #require(UUID(uuidString: "ABCDEF01-1234-5678-9ABC-DEF012345678"))
            let text = "harbour lantern"
            let chunk = Chunk(id: id, sourceID: "source", startOffset: 0,
                              length: text.count, text: text,
                              hlc: HLC(physicalTime: 1_000, logicalCount: 0, nodeID: 1))
            let probe = Engram(block0: 1, block1: 0, block2: 0, block3: 0)
            try await bundles.insert([chunk], now: now)
            try await index.index(itemID: id.uuidString,
                                  tokens: CorpusDefaultTokenizer().keywordTokens(text))
            try await vectors.addVector(itemID: id.uuidString.lowercased(), engram: probe,
                                        modelID: "test-model", modelVersion: "1.0", filedAt: now)
            let hits = try await HybridRecall.recall(probe: probe, query: text, modelID: "test-model",
                                                    limit: 5, vectorStore: vectors,
                                                    invertedIndex: index, bundleStore: bundles)
            let hit = try #require(hits.first)
            #expect(hits.count == 1)
            #expect(hit.chunk.id == id)
            #expect(hit.vectorScore != nil)
            #expect(hit.keywordScore != nil)
        }
    }

    @Test func defaultsMatchDocumentedValues() {
        let config = HybridRecallConfiguration()
        #expect(config.vectorWeight == 0.6)
        #expect(config.keywordWeight == 0.4)
        #expect(config.rrfK == 60)
        #expect(config.mmrLambda == nil)
    }

    @Test func customInitStoresAllFields() {
        let config = HybridRecallConfiguration(
            vectorWeight: 0.7,
            keywordWeight: 0.3,
            rrfK: 10,
            mmrLambda: 0.5
        )
        #expect(config.vectorWeight == 0.7)
        #expect(config.keywordWeight == 0.3)
        #expect(config.rrfK == 10)
        #expect(config.mmrLambda == 0.5)
    }

    @Test func fieldsAreMutable() {
        var config = HybridRecallConfiguration()
        config.vectorWeight = 0.9
        config.mmrLambda = 0.25
        #expect(config.vectorWeight == 0.9)
        #expect(config.mmrLambda == 0.25)
    }
}
