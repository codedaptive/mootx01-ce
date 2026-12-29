import CorpusKitTestSupport
import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitProviders
import SynapseKit
import EngramLib

@Suite("Corpus sub-span scoring", .serialized, .scratchDirectory)
struct CorpusScoreSubSpansTests {
    /// INTERFACE:775; twin: rust/tests/sub_span_scoring_tests/engine_and_corpus.rs corpus_score_sub_spans_chunk_path_returns_results.
    @Test func corpusScoreSubSpansChunkPathReturnsResults() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let corpus = try await Corpus(storage: makeScratchStorage(),
                models: [.lsa(provider: CorpusDirectionalProvider())])
            try await corpus.ingest("alpha alpha alpha", sourceID: "source1", now: SubSpanRangesTests.testNow)
            try await corpus.ingest("omega omega omega", sourceID: "source2", now: SubSpanRangesTests.testNow)
            let result = await corpus.scoreSubSpans(query: "alpha alpha alpha", sourceIDs: ["source1", "source2"])
            let matching = try #require(result.scores["source1"])
            let other = try #require(result.scores["source2"])
            #expect(result.scores.count == 2)
            #expect(matching > other)
        }
    }
}
