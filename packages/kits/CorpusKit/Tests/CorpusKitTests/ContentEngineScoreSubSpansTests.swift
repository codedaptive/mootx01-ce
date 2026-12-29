import CorpusKitTestSupport
import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitProviders
import SynapseKit
import EngramLib

// MARK: - §6a: CorpusDocumentStore integration
/// Exercises `CorpusContentEngine.scoreSubSpans(query:candidateIDs:)`:
/// the engine wires `self.source` (CorpusDocumentStore) and
/// `slots[0].provider` (the model's EmbeddingProvider) to SubSpanScoring.score.
///
/// Uses `directionalModel()` — the same provider used in DiscriminationSignalTests.
/// The fixture verifies that indexed content is reachable via scoreSubSpans and
/// that the scored candidate is returned. The rescue-quality assertion (true answer
/// ranks first) is fully covered in §5; this section focuses on delegation fidelity.
@Suite("§6a CorpusContentEngine — scoreSubSpans delegation", .serialized, .scratchDirectory)
struct ContentEngineScoreSubSpansTests {

    @Test("scoreSubSpans returns non-empty result for indexed content")
    func delegationReturnsResult() async throws {
        let (engine, store) = try await makeEngine(model: directionalModel())

        _ = try await store.put("alpha alpha alpha", id: "doc1", now: SubSpanRangesTests.testNow)
        _ = try await store.put("omega omega omega", id: "doc2", now: SubSpanRangesTests.testNow)

        // scoreSubSpans does NOT require indexContent — it resolves records
        // directly via the source. Verify it works without prior indexContent.
        let results = await engine.scoreSubSpans(
            query: "alpha alpha alpha",
            candidateIDs: ["doc1", "doc2"])

        // Both candidates are in the source and are scored.
        // directionalModel maps texts to one-hot by token-sum:
        //   "alpha alpha alpha" and "omega omega omega" map to distinct slots,
        //   each scoring non-zero against the query.
        //
        // We assert non-empty (delegation succeeded) and that doc1 outscores
        // doc2 (query matches doc1's direction, not doc2's).
        #expect(!results.scores.isEmpty,
            "scoreSubSpans must return scored results for content in the source")

        let score1 = results.scores["doc1"] ?? 0.0
        let score2 = results.scores["doc2"] ?? 0.0
        #expect(score1 > score2,
            "doc1 (matching query direction) must outscore doc2; got doc1=\(score1), doc2=\(score2)")
    }

    @Test("scoreSubSpans with absent candidateIDs returns empty or partial result")
    func absentCandidatesOmitted() async throws {
        let (engine, store) = try await makeEngine(model: directionalModel())
        _ = try await store.put("alpha alpha alpha", id: "present", now: SubSpanRangesTests.testNow)

        let results = await engine.scoreSubSpans(
            query: "alpha alpha alpha",
            candidateIDs: ["present", "nonexistent_id"])

        // "present" is in the source; "nonexistent_id" is not.
        #expect(results.scores["present"] != nil,
            "candidate present in source must be scored")
        #expect(results.scores["nonexistent_id"] == nil,
            "candidate absent from source must be omitted (implicit 0.0)")
    }
}
