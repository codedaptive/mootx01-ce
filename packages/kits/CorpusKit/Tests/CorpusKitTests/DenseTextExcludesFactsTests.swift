import Testing
import CorpusKitTestSupport
@testable import CorpusKit

@Suite struct DenseTextExcludesFactsTests {
    @Test func perRecordIndexEmbedsVerbatimTextNotFacts() async throws {
        let provider = DenseRecordingProvider()
        let engine = try await denseTestEngine([denseTestRecord("a")], provider: provider)
        try await engine.indexContent(id: "a", now: denseTestNow)
        #expect(await provider.recordedInputs() == ["plain words"])
    }

    @Test func denseCompositionTextStillEmbeddedWhenSet() async throws {
        let provider = DenseRecordingProvider()
        let engine = try await denseTestEngine([denseTestRecord("a", denseText: "dense words")], provider: provider)
        try await engine.indexContent(id: "a", now: denseTestNow)
        #expect(await provider.recordedInputs() == ["dense words"])
    }

    @Test func keywordLaneKeepsTheSupplement() async throws {
        let provider = DenseRecordingProvider()
        let engine = try await denseTestEngine([denseTestRecord("a")], provider: provider)
        try await engine.indexContent(id: "a", now: denseTestNow)
        #expect(try await engine.bm25TopK(query: "louvre", limit: 10).map(\.id) == ["a"])
    }
}
