// RecallShapeAntiSimilarTests+AntiSimilarLane.swift
// RecallShapeAntiSimilarTests: cases (a)-(d), the anti-similar lane, its distinctness, signed weights and nil/empty back-compat (suite declared in RecallShapeAntiSimilarTests.swift).

import Testing
import Foundation
import LocusKit
import CorpusKit
import CorpusKitWholeRecordDense
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension RecallShapeAntiSimilarTests {
    // MARK: - (a) anti-similar lane surfaces dissimilar drawers

    /// A drawer in the most-dissimilar tail is DROPPED from the dense top-K under
    /// nearest (no dense provenance), but RETRIEVED under anti-similarity (the
    /// lane now keeps the farthest sources) — so it gains `vectorDense` provenance.
    /// A reweighting cannot move provenance to a drawer the lane never retrieved,
    /// so this is the anti-similarity signature.
    @Test("an anti-similar dense lane surfaces dissimilar drawers in unionBest")
    func antiSimilarLaneSurfacesDissimilar() async throws {
        let (kit, handle, ids, query) = try await openLargeEstate(owner: "antisim-surface-owner")

        let nearest = try await kit.recall(handle, unionBestRRF(query: query), now: testSupportEstateInstant.addingTimeInterval(3_600))
        let dropped = someNearestDroppedDrawer(nearest, ids: ids)
        let droppedID = try #require(dropped,
            "test setup: the corpus must exceed frontierK so the dense top-K drops a dissimilar tail")
        // Sanity: the dropped drawer has no dense provenance under nearest.
        #expect(!hasDenseProvenance(droppedID, in: nearest))

        let anti = try await kit.recall(
            handle, unionBestRRF(query: query, antiSimilarLanes: ["dense:\(Self.miniLMID)"]), now: testSupportEstateInstant.addingTimeInterval(3_600))
        // Under anti-similarity the most-dissimilar drawers are now the dense
        // lane's top-K, so the tail drawer nearest dropped now gains dense provenance.
        #expect(hasDenseProvenance(droppedID, in: anti),
            "anti-similar dense lane must surface the dissimilar drawer that nearest dropped")
    }

    // MARK: - (b) DISTINCTNESS — anti-sim+positive ≠ nearest+negative

    /// The core invariant: anti-similarity (forward the dissimilar) and
    /// a negative weight (demote the similar) are DISTINCT operations and produce
    /// DIFFERENT results on the same fixture.
    ///
    ///   • anti-similar + positive weight — the store returns the FARTHEST sources
    ///     and FORWARDS them: a most-dissimilar tail drawer GAINS dense provenance.
    ///   • nearest + negative weight       — the store returns the NEAREST sources
    ///     and SUBTRACTS their mass: a most-dissimilar tail drawer gains NO dense
    ///     provenance (it was never retrieved — only its rank mass, had it been
    ///     near, would be subtracted).
    ///
    /// The decisive, fixture-robust distinction is dense provenance on the
    /// dissimilar drawer: present under anti-similarity, absent under a negative
    /// weight.
    @Test("anti-similar+positive weight differs from nearest+negative weight")
    func antiSimilarDistinctFromNegativeWeight() async throws {
        let (kit, handle, ids, query) = try await openLargeEstate(owner: "antisim-distinct-owner")
        let denseKey = "dense:\(Self.miniLMID)"

        let baseline = try await kit.recall(handle, unionBestRRF(query: query), now: testSupportEstateInstant.addingTimeInterval(3_600))
        let droppedID = try #require(someNearestDroppedDrawer(baseline, ids: ids),
            "test setup: the corpus must exceed frontierK so a dissimilar tail drawer is dropped")

        let antiResult = try await kit.recall(
            handle, unionBestRRF(query: query, laneWeights: [denseKey: 1.0],
                                 antiSimilarLanes: [denseKey]), now: testSupportEstateInstant.addingTimeInterval(3_600))

        let negResult = try await kit.recall(
            handle, unionBestRRF(query: query, laneWeights: [denseKey: -1.0]), now: testSupportEstateInstant.addingTimeInterval(3_600))

        // Anti-similarity gives the dissimilar drawer dense provenance…
        #expect(hasDenseProvenance(droppedID, in: antiResult),
            "anti-similar path must give the dissimilar drawer dense provenance (it forwards the farthest)")
        // …whereas the negative-weight path never retrieves it — no dense provenance.
        #expect(!hasDenseProvenance(droppedID, in: negResult),
            "negative-weight path must NOT give the dissimilar drawer dense provenance (never retrieved)")
    }

    // MARK: - (c) anti-similar composes with a signed weight

    /// A lane can be anti-similar AND signed — the store returns the FARTHEST
    /// sources, then the lane FORWARDS (w>0) or SUPPRESSES (w<0) them. Both target
    /// the dissimilar (farthest) drawer — the anti-similar RETRIEVAL is the same;
    /// only the vote sign differs. Both therefore give the dissimilar drawer dense
    /// provenance (a w<0 signal still contributed — subtracted — mass).
    @Test("anti-similar composes with a signed weight")
    func antiSimilarComposesWithWeight() async throws {
        let (kit, handle, ids, query) = try await openLargeEstate(owner: "antisim-compose-owner")
        let denseKey = "dense:\(Self.miniLMID)"

        let baseline = try await kit.recall(handle, unionBestRRF(query: query), now: testSupportEstateInstant.addingTimeInterval(3_600))
        let droppedID = try #require(someNearestDroppedDrawer(baseline, ids: ids),
            "test setup: the corpus must exceed frontierK so a dissimilar tail drawer is dropped")

        let forwardResult = try await kit.recall(
            handle, unionBestRRF(query: query, laneWeights: [denseKey: 1.0],
                                 antiSimilarLanes: [denseKey]), now: testSupportEstateInstant.addingTimeInterval(3_600))
        let suppressResult = try await kit.recall(
            handle, unionBestRRF(query: query, laneWeights: [denseKey: -1.0],
                                 antiSimilarLanes: [denseKey]), now: testSupportEstateInstant.addingTimeInterval(3_600))

        // Both anti-similar paths retrieved the dissimilar drawer (same farthest
        // scan) — proving the anti-similar RETRIEVAL is independent of vote sign.
        #expect(hasDenseProvenance(droppedID, in: forwardResult),
            "anti-similar+forward must give the dissimilar drawer dense provenance")
        #expect(hasDenseProvenance(droppedID, in: suppressResult),
            "anti-similar+suppress still contributed (negative) mass to the dissimilar drawer")
    }

    // MARK: - (d) back-compat — nil/empty antiSimilarLanes is byte-identical

    /// nil shape and an explicit empty-anti-similar shape must produce
    /// BYTE-IDENTICAL unionBest output — ids, order, fused finals, and dense
    /// column. This is the back-compat contract: no anti-similar lane ⇒ every
    /// dense lane is nearest ⇒ today's behaviour.
    @Test("nil shape and empty antiSimilarLanes are byte-identical in unionBest")
    func emptyAntiSimilarEqualsNil() async throws {
        let (kit, handle, _, query) = try await openLargeEstate(owner: "antisim-backcompat-owner")

        // A genuinely nil shape (the pre-antisim production path) and an explicit
        // empty-anti-similar shape with otherwise-neutral weights must produce
        // BYTE-IDENTICAL output. Both use the engine's default frontierK (no
        // override) so the whole corpus is in the dense pool — a pure back-compat
        // comparison with no truncation involved.
        func req(_ shape: RecallShape?) -> GLKRecallRequest {
            GLKRecallRequest(
                frame: RecallFrame(
                    filterChain: [.unconfirmed],
                    hydrationLevel: .structured,
                    ordering: .byEventTimeDesc),
                mode: .unionBest, scoring: .rrf, limit: Self.drawerCount,
                fallback: .failClosed,
                queryText: query, origin: .internal, recallShape: shape)
        }
        let emptyShape = RecallShape(antiSimilarLanes: [])

        let nilResult = try await kit.recall(handle, req(nil), now: testSupportEstateInstant.addingTimeInterval(3_600))
        let emptyResult = try await kit.recall(handle, req(emptyShape), now: testSupportEstateInstant.addingTimeInterval(3_600))

        #expect(nilResult.hits.map(\.id) == emptyResult.hits.map(\.id),
            "empty antiSimilarLanes must produce the same unionBest id order as nil shape")
        for (a, b) in zip(nilResult.hits, emptyResult.hits) {
            #expect(a.id == b.id)
            #expect(a.score.final == b.score.final,
                "unionBest fused final must be byte-identical; \(a.id): nil=\(a.score.final) empty=\(b.score.final)")
            #expect(a.score.dense == b.score.dense,
                "unionBest dense column must be byte-identical; \(a.id): nil=\(a.score.dense) empty=\(b.score.dense)")
        }
    }
}
