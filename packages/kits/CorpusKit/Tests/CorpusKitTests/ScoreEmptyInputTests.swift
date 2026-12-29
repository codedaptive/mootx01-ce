import CorpusKitTestSupport
import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitProviders
import SynapseKit
import EngramLib

// MARK: - §3: score() — empty-input fast-path
@Suite("§3 score() — empty-input guard returns empty dict", .serialized, .scratchDirectory)
struct ScoreEmptyInputTests {

    // §3a — empty query string → empty dict without hitting provider.
    @Test("empty query → empty dict") func emptyQuery() async {
        // The throwing provider is never called: the guard fires first.
        let provider = SubSpanRangesTests.ThrowingFloatProvider()
        let source = SubSpanRangesTests.MapContentSource(backing: ["a": makeRecord("a", text: "hello world")])
        let result = await SubSpanScoring.score(
            query: "", candidateIDs: ["a"], source: source, provider: provider)
        #expect(result.scores.isEmpty, "empty query must return empty dict without calling provider")
    }

    // §3b — empty candidateIDs → empty dict without hitting source.
    @Test("empty candidateIDs → empty dict") func emptyCandidateIDs() async {
        let provider = SubSpanRangesTests.ThrowingFloatProvider()
        let source = SubSpanRangesTests.MapContentSource(backing: ["a": makeRecord("a", text: "hello world")])
        let result = await SubSpanScoring.score(
            query: "hello", candidateIDs: [], source: source, provider: provider)
        #expect(result.scores.isEmpty, "empty candidateIDs must return empty dict without calling source")
    }
}
