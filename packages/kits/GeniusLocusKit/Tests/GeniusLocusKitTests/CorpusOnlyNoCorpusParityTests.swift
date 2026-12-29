// CorpusOnlyNoCorpusParityTests.swift
// The no-corpus paths of corpusOnly and hybrid (GENIUSLOCUSKIT_SPEC § FAIL_LOUD stage
// vocabulary): corpusOnly + allowDegraded serves the locusOnly result under the
// corpusOnly stage names, and hybrid with no corpus fuses the locus lane alone
// at its Shape weight. Setup is CorpusOnlyAllowDegradedVocabularyTests'
// `openLocusOnlyEstateForDegradTest` (three drawers, no corpus).
// Rust twins: the snake_case names of these tests, in
// rust/tests/recall_scored_parity/no_corpus_parity.rs.

import Testing
import Foundation
import LocusKit
@testable import GeniusLocusKit

@Suite("§14 Degradation — corpusOnly and hybrid with no corpus", .serialized)
struct CorpusOnlyNoCorpusParityTests {

    /// An anchorable query: the phrase "rio de janeiro" anchors to Q8678
    /// (QueryLatticeAnchor's golden pin), so a recall that compiled a sketch
    /// would carry an anchor and the nil-anchor checks below can fail.
    private static let anchoredQuery = "Where is Rio de Janeiro?"

    private func request(
        mode: GLKRecallMode, scoring: GLKRecallScoring, fallback: RecallFallbackPolicy,
        ordering: Ordering = .byEventTimeDesc, shape: RecallShape? = nil
    ) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured, ordering: ordering),
            mode: mode, scoring: scoring, limit: 5, fallback: fallback,
            queryText: Self.anchoredQuery, origin: .internal, recallShape: shape)
    }

    /// SPEC § FAIL_LOUD: the no-corpus path keeps the requested mode's stage name, so
    /// discriminative on a degraded corpusOnly records `corpusOnly.discriminative`.
    @Test("corpusOnly allowDegraded + discriminative: records corpusOnly.discriminative")
    func corpusOnlyAllowDegradedDiscriminativeRecordsCorpusStage() async throws {
        let (kit, handle, _) = try await CorpusOnlyAllowDegradedVocabularyTests
            .openLocusOnlyEstateForDegradTest(ownerSuffix: "np-disc")
        let result = try await kit.recall(
            handle, request(mode: .corpusOnly, scoring: .discriminative, fallback: .allowDegraded), now: fixedReferenceTime.addingTimeInterval(3_600))
        #expect(result.degradedStages == ["corpusOnly.degraded", "corpusOnly.discriminative"])
    }

    /// corpusOnly + allowDegraded serves the locusOnly result: plan mode
    /// locusOnly, no lattice anchor though the query anchors, every final 1.0,
    /// and the frame's order.
    /// The frame orders by event time ascending, so a result ranked by event
    /// time descending (the hybrid locus key) would fail.
    @Test("corpusOnly allowDegraded + rrf: the locusOnly result")
    func corpusOnlyAllowDegradedMatchesLocusOnly() async throws {
        let (kit, handle, drawerIDs) = try await CorpusOnlyAllowDegradedVocabularyTests
            .openLocusOnlyEstateForDegradTest(ownerSuffix: "np-lo")
        let result = try await kit.recall(handle, request(
            mode: .corpusOnly, scoring: .rrf, fallback: .allowDegraded, ordering: .byEventTimeAsc), now: fixedReferenceTime.addingTimeInterval(3_600))
        #expect(result.plan.effectiveMode == .locusOnly)
        #expect(QueryLatticeAnchor.derive(from: Self.anchoredQuery).qid == "Q8678")
        #expect(result.queryLatticeAnchor == nil)
        #expect(result.hits.map(\.score.final) == [1.0, 1.0, 1.0])
        // Captured at +0 s, +1 s, +2 s: ascending event time is capture order.
        #expect(result.hits.map(\.id) == drawerIDs)
    }

    /// hybrid with no corpus fuses the locus lane alone at its Shape weight
    /// (RRF, k = 60, 1-based ranks over event time descending): weight 0 votes
    /// for nothing; weight 2 gives the newest drawer 2/61, then 2/62, 2/63.
    /// No sketch is compiled without a corpus, so the anchorable query carries
    /// no lattice anchor.
    @Test("hybrid, no corpus: the locus lane at its Shape weight")
    func hybridNoCorpusAppliesLocusWeight() async throws {
        let zero = try await CorpusOnlyAllowDegradedVocabularyTests
            .openLocusOnlyEstateForDegradTest(ownerSuffix: "np-hy0")
        let zeroResult = try await zero.kit.recall(zero.handle, request(
            mode: .hybrid, scoring: .rrf, fallback: .failClosed,
            shape: RecallShape(laneWeights: ["locus": 0])), now: fixedReferenceTime.addingTimeInterval(3_600))
        #expect(zeroResult.hits.isEmpty, "a locus lane at weight 0 must return no hits; got \(zeroResult.hits.map(\.id))")

        let two = try await CorpusOnlyAllowDegradedVocabularyTests
            .openLocusOnlyEstateForDegradTest(ownerSuffix: "np-hy2")
        let twoResult = try await two.kit.recall(two.handle, request(
            mode: .hybrid, scoring: .rrf, fallback: .failClosed,
            shape: RecallShape(laneWeights: ["locus": 2.0])), now: fixedReferenceTime.addingTimeInterval(3_600))
        let ids = two.drawerIDs
        #expect(twoResult.hits.map(\.id) == [ids[2], ids[1], ids[0]])
        #expect(twoResult.hits.map(\.score.final) == [Float(2.0 / 61.0), Float(2.0 / 62.0), Float(2.0 / 63.0)])
        #expect(QueryLatticeAnchor.derive(from: Self.anchoredQuery).qid == "Q8678")
        #expect(twoResult.queryLatticeAnchor == nil)
    }
}
