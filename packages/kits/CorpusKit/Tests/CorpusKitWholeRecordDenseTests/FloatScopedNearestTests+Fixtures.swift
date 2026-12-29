import CorpusKitTestSupport
import Foundation
@testable import CorpusKit
@testable import CorpusKitWholeRecordDense
import CorpusKitProviders

extension FloatScopedNearestTests {
    /// Thirty indexed documents `doc00` … `doc29` under the two spread signals:
    /// enough rows that a scope of ten ranks below the estate-wide head.
    func makeThirtyDocEngine() async throws -> CorpusContentEngine {
        let storage = try makeScratchStorage()
        let config = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
        let store = CorpusDocumentStore(storage: storage)
        let engine = try await CorpusContentEngine(
            storage: storage, configuration: config, source: store,
            models: [.randomIndexing(provider: FloatSimilarityEmbeddedTests.SpreadEmbeddingProvider(modelID: "test-spread-a")),
                     .randomIndexing(provider: FloatSimilarityEmbeddedTests.SpreadEmbeddingProvider(modelID: "test-spread-b"))])
        for i in 0..<30 {
            let id = String(format: "doc%02d", i)
            _ = try await store.put("text \(i) of thirty", id: id, now: FloatSimilarityEmbeddedTests.embeddedNow)
            try await engine.indexContent(id: id, now: FloatSimilarityEmbeddedTests.embeddedNow)
        }
        return engine
    }

    /// The scope the scoped tests read: every third document.
    static let scopedTestScope: Set<String> = Set(stride(from: 0, to: 30, by: 3).map { String(format: "doc%02d", $0) })

    /// Brute force over `scope`: every scoped id's back-fill similarity per
    /// signal, ranked nearest (or farthest) first with ties by id, cut at `limit`.
    func bruteForceScoped(
        _ engine: CorpusContentEngine, query: String, scope: Set<String>, limit: Int, nearest: Bool
    ) async -> [String: [(itemID: String, similarity: Float)]] {
        let vectors = await engine.embedQueryPerSignal(query)
        let sims = await engine.floatSimilarityPerSignal(queryVectors: vectors, contentIDs: scope.sorted())
        var out: [String: [(itemID: String, similarity: Float)]] = [:]
        for entry in sims {
            let ranked = entry.similarities.map { (itemID: $0.key, similarity: $0.value) }.sorted { a, b in
                if a.similarity != b.similarity { return nearest ? a.similarity > b.similarity : a.similarity < b.similarity }
                return a.itemID < b.itemID
            }
            out[entry.modelID] = Array(ranked.prefix(limit))
        }
        return out
    }

    /// The scoped nearest ids of "text 7 of thirty" over every third document,
    /// limit 4, under the spread provider. Both ports assert it verbatim.
    static let scopedConformanceVector: [String] = ["doc09", "doc15", "doc00", "doc06"]
}
