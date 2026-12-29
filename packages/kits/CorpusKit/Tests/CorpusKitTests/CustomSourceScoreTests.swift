import CorpusKitTestSupport
import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitProviders
import SynapseKit
import EngramLib

// MARK: - §6b: Custom CorpusContentSource integration
/// Exercises `SubSpanScoring.score()` directly with a `MapContentSource`
/// (the custom CorpusContentSource path that GLK's LocusKit-backed adapter
/// also uses). Verifies that the N-serial default `records(for:)` implementation
/// on CorpusContentSource is exercised correctly (MapContentSource does not
/// override `records(for:)`).
@Suite("§6b Custom CorpusContentSource — source-protocol path", .serialized, .scratchDirectory)
struct CustomSourceScoreTests {

    @Test("custom source path scores candidates correctly") func customSourceScoring() async throws {
        let provider = SubSpanRangesTests.FirstTokenRoutingProvider()
        let source = SubSpanRangesTests.MapContentSource(backing: [
            "answer": makeRecord("answer", "target target target target target target target target"),
            "noise1": makeRecord("noise1", "noise noise noise noise noise noise noise noise"),
            "noise2": makeRecord("noise2", "noise noise noise noise noise noise noise noise"),
        ])

        let results = await SubSpanScoring.score(
            query: "target",
            candidateIDs: ["answer", "noise1", "noise2"],
            source: source,
            provider: provider,
            windowTokens: 4, overlapTokens: 0)

        let answerScore = try #require(results.scores["answer"],
            "answer must be scored by custom source path")
        let noise1Score = try #require(results.scores["noise1"],
            "noise1 must be scored (non-zero cosine with query)")

        // "answer": all sub-spans start with "target" → vec_A → norm 1.0
        #expect(abs(answerScore - 1.0) < 0.001,
            "answer must score 1.0 via custom source; got \(answerScore)")
        // "noise1": all sub-spans → vec_B → norm 0.5
        #expect(abs(noise1Score - 0.5) < 0.001,
            "noise1 must score 0.5 via custom source; got \(noise1Score)")
        // answer must rank above noise.
        #expect(answerScore > noise1Score)
    }
}
