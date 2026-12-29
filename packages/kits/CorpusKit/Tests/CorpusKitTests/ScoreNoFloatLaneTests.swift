import CorpusKitTestSupport
import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitProviders
import SynapseKit
import EngramLib

// MARK: - §4: score() — provider without float lane
@Suite("§4 score() — provider without float lane returns empty dict", .serialized, .scratchDirectory)
struct ScoreNoFloatLaneTests {

    // §4a — provider that throws on embedFloat causes empty result.
    @Test("throwing embedFloat → empty dict (silent degradation)") func throwingProvider() async {
        let provider = SubSpanRangesTests.ThrowingFloatProvider()
        let source = SubSpanRangesTests.MapContentSource(backing: [
            "doc1": makeRecord("doc1", "this is a document"),
            "doc2": makeRecord("doc2", "another document here"),
        ])
        let result = await SubSpanScoring.score(
            query: "document", candidateIDs: ["doc1", "doc2"],
            source: source, provider: provider)
        // Provider opt-out: empty dict, no crash.
        #expect(result.scores.isEmpty,
            "provider without float lane must return empty dict; got \(result)")
    }
}
