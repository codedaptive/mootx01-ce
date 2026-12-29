import Foundation
import Testing
import CorpusKitTestSupport
@testable import CorpusKit

@Suite(.serialized, .scratchDirectory)
struct InvertedIndexStoreSharedIntegrationTests {
    @Test(arguments: ["corpus", "content-engine"])
    func writesReachOtherHandles(_ kind: String) async throws {
        let storage = try makeScratchStorage()
        let now = Date(timeIntervalSinceReferenceDate: 1_000_000)
        defer { Task { await storage.close() } }

        if kind == "corpus" {
            let a = try await Corpus(storage: storage, models: [.deterministic])
            try await a.ingest("harbour lantern", sourceID: "seed", now: now)
            let b = try await InvertedIndexStore.openForStorage(storage: storage)
            let tokenizer = CorpusDefaultTokenizer()
            _ = try await b.topK(queryTerms: tokenizer.keywordTokens("harbour"), k: 10)
            try await a.ingest("quartzmeridian beacon", sourceID: "new-source", now: now)
            let chunks = try await BundleStore(storage: storage).chunksForSource("new-source")
            try #require(chunks.count == 1)
            let hits = try await b.topK(queryTerms: tokenizer.keywordTokens("quartzmeridian"), k: 10)
            #expect(hits.map(\.itemID) == [chunks[0].id.uuidString])
        } else {
            let a = try await CorpusContentEngine(standaloneOn: storage, models: [.deterministic])
            try await a.ingest("harbour lantern", contentID: "seed", now: now)
            let b = try await CorpusContentEngine(standaloneOn: storage, models: [.deterministic])
            _ = try await b.bm25TopK(query: "harbour", limit: 10)
            try await a.ingest("quartzmeridian beacon", contentID: "new-content", now: now)
            #expect(try await b.bm25TopK(query: "quartzmeridian", limit: 10).map(\.id) == ["new-content"])
        }
    }
}
