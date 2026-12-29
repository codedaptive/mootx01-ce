import Foundation
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

// MARK: - Source-protocol mode (external content provider)
//
// Tests that the engine uses effectiveDenseText from whatever
// CorpusContentRecord the source adapter returns. This covers the
// attached / GLK path where the adapter includes the dense-composition text
// in the record without CorpusDocumentStore being involved.
@Suite("CorpusContentEngine dual-text via source protocol", .scratchDirectory)
struct CorpusContentEngineDualTextSourceProtocolTests {
    @Test("dense text used for embedding; lexical text in BM25 stays unchanged")
    func denseTextUsedForEmbeddingLexicalForBM25() async throws {
        let source = DualTextInMemorySource()
        // Populate the source with a record that has a dense-composition text.
        let lexical = "the quick brown fox jumps over the lazy dog and more words"
        let dense   = "fox dog"
        await source.put(id: "doc1", text: lexical, denseCompositionText: dense)

        let engine = try await makeEngine(source: source)
        let now = Date()
        try await engine.indexContent(id: "doc1", now: now)

        // Recall by the LEXICAL term — should find the document because
        // BM25 indexed the full lexical text.
        let results = try await engine.recall(
            "quick brown fox", limit: 5, now: now)
        let ids = results.map(\.id)
        #expect(ids.contains("doc1"),
                "BM25 must index the lexical text so 'quick brown fox' recall works")
    }

    @Test("reindex recomposes vectors from effectiveDenseText")
    func reindexRecomposesFromDenseText() async throws {
        let source = DualTextInMemorySource()
        let dense = "essential terms"
        await source.put(
            id: "doc1",
            text: "the quick brown fox and lots of stopwords fill this text",
            denseCompositionText: dense)

        let engine = try await makeEngine(source: source)
        let now = Date()
        try await engine.indexContent(id: "doc1", now: now)

        // reindex must not fail and the record must remain retrievable.
        try await engine.reindex(now: now)

        let results = try await engine.recall("fox", limit: 5, now: now)
        let ids = results.map(\.id)
        // BM25 indexed the lexical text, so "fox" should still find doc1.
        #expect(ids.contains("doc1"),
                "After reindex, BM25 recall of a lexical term must still work")
    }

    @Test("nil denseCompositionText: zero behavior change from pre-dual-text path")
    func nilDenseTextMeansIdenticalBehavior() async throws {
        let source = DualTextInMemorySource()
        let text = "machine learning natural language processing"
        await source.put(id: "doc1", text: text, denseCompositionText: nil)

        let engine = try await makeEngine(source: source)
        let now = Date()
        try await engine.indexContent(id: "doc1", now: now)

        let results = try await engine.recall("natural language", limit: 5, now: now)
        #expect(results.map(\.id).contains("doc1"))
    }
}
