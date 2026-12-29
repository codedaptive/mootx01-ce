import CorpusKitTestSupport
import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitProviders
import SynapseKit
import EngramLib

// MARK: - §5: Sub-span rescue fixture
/// The 1.0.x scenario: whole-doc cosine fails to separate the true answer
/// from distractors, but sub-span max-cosine ranks it first.
///
/// Fixture design:
///   - Provider: `FirstTokenRoutingProvider`
///     • text starting with "target" → vec_A = [1.0, 0.0]
///     • other text → vec_B = [0.0, 1.0]
///   - Query: "target" → vec_A
///   - True answer text: "noise noise noise noise target target target target"
///     • whole-doc: starts with "noise" → vec_B → cosine(A,B)=0 → norm=0.5
///     • window=4, overlap=0: window 1 = "target target target target" →
///       vec_A → cosine(A,A)=1 → norm=1.0 — the rescue sub-span
///     • max-cosine = 1.0
///   - Distractor text: "noise noise noise noise noise noise noise noise"
///     • all windows start with "noise" → vec_B → norm=0.5 for all
///     • max-cosine = 0.5
///
/// Score assertion: trueAnswer (1.0) > distractor (0.5). ✓
@Suite("§5 Sub-span rescue fixture (saturation recovery)", .serialized, .scratchDirectory)
struct SubSpanRescueTests {

    @Test("sub-span max-cosine ranks true answer above distractors")
    func rescueFixture() async throws {
        let provider = SubSpanRangesTests.FirstTokenRoutingProvider()

        // true answer: 4 "noise" tokens + 4 "target" tokens.
        // With window=4, overlap=0: two windows.
        //   Window 0 → "noise noise noise noise" → vec_B → norm 0.5
        //   Window 1 → "target target target target" → vec_A → norm 1.0
        let trueAnswerText = "noise noise noise noise target target target target"

        // distractors: only "noise" tokens; no "target" sub-span.
        let distractor1Text = "noise noise noise noise noise noise noise noise"
        let distractor2Text = "noise noise noise noise noise noise noise noise"

        let source = SubSpanRangesTests.MapContentSource(backing: [
            "true_answer":  makeRecord("true_answer",  trueAnswerText),
            "distractor1":  makeRecord("distractor1",  distractor1Text),
            "distractor2":  makeRecord("distractor2",  distractor2Text),
        ])

        let results = await SubSpanScoring.score(
            query: "target",
            candidateIDs: ["true_answer", "distractor1", "distractor2"],
            source: source,
            provider: provider,
            windowTokens: 4,
            overlapTokens: 0)

        // All three candidates must appear: both vec_A cosine 1.0 (norm 1.0)
        // and vec_B cosine 0.0 (norm 0.5) are > 0.
        let trueScore      = try #require(results.scores["true_answer"],
            "true_answer must appear in scored results")
        let distScore1     = try #require(results.scores["distractor1"],
            "distractor1 must appear in scored results")
        let distScore2     = try #require(results.scores["distractor2"],
            "distractor2 must appear in scored results")

        // True answer must score above the distractors.
        #expect(trueScore > distScore1,
            "true_answer (\(trueScore)) must outscore distractor1 (\(distScore1))")
        #expect(trueScore > distScore2,
            "true_answer (\(trueScore)) must outscore distractor2 (\(distScore2))")

        // Exact score assertions: true answer = 1.0, distractors = 0.5.
        #expect(abs(trueScore - 1.0) < 0.001,
            "true_answer sub-span cosine must normalize to 1.0; got \(trueScore)")
        #expect(abs(distScore1 - 0.5) < 0.001,
            "distractor1 cosine 0.0 must normalize to 0.5; got \(distScore1)")
    }

    // §5b — candidate absent from source is not scored (absent ≠ 0.0 in dict).
    @Test("candidate absent from source is omitted from result") func absentCandidateOmitted() async {
        let provider = SubSpanRangesTests.FirstTokenRoutingProvider()
        let source = SubSpanRangesTests.MapContentSource(backing: [
            "present": makeRecord("present", "target target"),
        ])
        let results = await SubSpanScoring.score(
            query: "target",
            candidateIDs: ["present", "absent_id"],
            source: source,
            provider: provider,
            windowTokens: 4, overlapTokens: 0)
        // "present" must be scored; "absent_id" must be omitted.
        #expect(results.scores["present"] != nil,
            "candidate present in source must appear in results")
        #expect(results.scores["absent_id"] == nil,
            "candidate absent from source must be omitted (implicit 0.0)")
    }

    // §5c — effectiveDenseText is used when denseCompositionText is set.
    @Test("effectiveDenseText (denseCompositionText) is used for embedding") func dualTextEmbedding() async throws {
        let provider = SubSpanRangesTests.FirstTokenRoutingProvider()
        // text = "noise content" (starts with "noise" → vec_B)
        // denseCompositionText = "target enrichment" (starts with "target" → vec_A)
        // query = "target" → vec_A
        // Sub-span scoring uses effectiveDenseText = denseCompositionText,
        // so the score should be high (cosine 1.0 → norm 1.0).
        let record = CorpusContentRecord(
            id: "dual_text",
            revision: 1,
            digest: CorpusContentDigest.digest("noise content"),
            text: "noise content",
            filedAt: Date(timeIntervalSince1970: 1_000),
            denseCompositionText: "target enrichment")
        let source = SubSpanRangesTests.MapContentSource(backing: ["dual_text": record])
        let results = await SubSpanScoring.score(
            query: "target",
            candidateIDs: ["dual_text"],
            source: source,
            provider: provider,
            windowTokens: 4, overlapTokens: 0)
        let score = try #require(results.scores["dual_text"],
            "dual_text with denseCompositionText=target… must be scored")
        // denseCompositionText "target enrichment" → vec_A → cosine 1.0 → norm 1.0.
        #expect(abs(score - 1.0) < 0.001,
            "effectiveDenseText must be used; expected score 1.0, got \(score)")
    }
}
