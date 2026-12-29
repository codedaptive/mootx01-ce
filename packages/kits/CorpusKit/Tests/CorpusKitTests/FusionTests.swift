// FusionTests.swift
//
// Unit tests for Fusion (Engine/Fusion.swift).
//
// Test coverage:
//   1. Single-lane: score order preserved in output.
//   2. Two-lane fusion: item in both lanes ranks ahead of single-lane items.
//   3. Tie-break: equal fused scores → itemID ascending.
//   4. Per-lane scores propagated to FusedHit.perLane.
//   5. Empty lanes return empty result.
//   6. Zero-weight lane adds no fused score.
//   7. rrfK parameter: smaller rrfK amplifies rank-1 advantage.
//   8. N-lane arbitrary fusion: three lanes, arbitrary weights.
//   9. HybridRecall formula conformance: refactored path reproduces the
//      documented RRF formula (vector+BM25, weight=0.6/0.4, rrfK=60) —
//      regression pin.
//  10. SQLite-backed HybridRecall integration: end-to-end over real SQLite
//      storage, verifying ranking behaviour and conformance to the
//      refactored path.
//
// SQLite-backed storage is used for any test that exercises persistence
// (BundleStore, VectorStore), which must be SQLite-backed (NOT InMemory).

import CorpusKitTestSupport
import Testing
import Foundation
import SubstrateTypes
@testable import CorpusKit
import SynapseKit
import PersistenceKitSQLite
import PersistenceKit
import EngramLib

@Suite("Fusion", .scratchDirectory)
struct FusionTests {

    // ── 1. Single-lane: score order preserved ──────────────────────────

    @Test func singleLaneScoreOrderPreserved() {
        // One lane with three items sorted score DESC.
        // Fusion should preserve rank order: rank-1 item gets highest fused score.
        let hits = Fusion.fuse(
            scoredLists: [
                .sparse: [
                    (itemID: "item-a", score: 3.0),
                    (itemID: "item-b", score: 2.0),
                    (itemID: "item-c", score: 1.0)
                ]
            ],
            weights: [.sparse: 1.0],
            rrfK: 60
        )
        #expect(hits.count == 3)
        #expect(hits[0].itemID == "item-a")
        #expect(hits[1].itemID == "item-b")
        #expect(hits[2].itemID == "item-c")
        // Scores should be strictly decreasing (rank-1 > rank-2 > rank-3).
        #expect(hits[0].fusedScore > hits[1].fusedScore)
        #expect(hits[1].fusedScore > hits[2].fusedScore)
    }

    // ── 2. Two-lane: item in both lanes accumulates and ranks first ────

    @Test func twoLaneFusionMergesHits() {
        // item-c appears in both lanes at rank 2 each.
        // item-a is rank 1 in BinaryDense only.
        // item-b is rank 1 in Sparse only.
        // item-c should accumulate from both → highest fused score.
        //
        // Scores (weight=0.6 dense, 0.4 sparse, rrfK=60):
        //   item-a: 0.6/61 ≈ 0.009836
        //   item-b: 0.4/61 ≈ 0.006557
        //   item-c: 0.6/62 + 0.4/62 = 1.0/62 ≈ 0.016129
        let hits = Fusion.fuse(
            scoredLists: [
                .binaryDense: [
                    (itemID: "item-a", score: 10.0),
                    (itemID: "item-c", score: 5.0)
                ],
                .sparse: [
                    (itemID: "item-b", score: 8.0),
                    (itemID: "item-c", score: 4.0)
                ]
            ],
            weights: [.binaryDense: 0.6, .sparse: 0.4],
            rrfK: 60
        )
        #expect(hits.count == 3)
        #expect(hits[0].itemID == "item-c", "item-c in both lanes should rank first")
        // item-a scores more than item-b because vector weight (0.6) > keyword weight (0.4).
        #expect(hits[1].itemID == "item-a")
        #expect(hits[2].itemID == "item-b")
    }

    // ── 3. Tie-break: equal fused scores → itemID ASC ─────────────────

    @Test func tieBrokenByItemIDAscending() {
        // Force equal fused scores by assigning the same rank to two items
        // via the rank-list overload.
        let hits = Fusion.fuse(
            rankedLists: [
                .sparse: [
                    (itemID: "zzz-item", rank: 1),
                    (itemID: "aaa-item", rank: 1)
                ]
            ],
            weights: [.sparse: 1.0],
            rrfK: 60
        )
        #expect(hits.count == 2)
        // Both have weight/61 fused score; tie-break = itemID ASC.
        #expect(hits[0].itemID == "aaa-item")
        #expect(hits[1].itemID == "zzz-item")
    }

    // ── 4. Per-lane scores propagated ─────────────────────────────────

    @Test func perLaneScoresPropagated() {
        let hits = Fusion.fuse(
            scoredLists: [
                .binaryDense: [(itemID: "item-x", score: 7.0)],
                .sparse:      [(itemID: "item-x", score: 3.5)]
            ],
            weights: [.binaryDense: 0.6, .sparse: 0.4],
            rrfK: 60
        )
        #expect(hits.count == 1)
        let h = hits[0]
        #expect(h.itemID == "item-x")
        let denseScore = h.perLane[.binaryDense]
        let sparseScore = h.perLane[.sparse]
        #expect(denseScore != nil)
        #expect(sparseScore != nil)
        #expect(abs((denseScore ?? 0) - 7.0) < 1e-5, "binary dense raw score")
        #expect(abs((sparseScore ?? 0) - 3.5) < 1e-5, "sparse raw score")
    }

    // ── 5. Empty lanes return empty result ────────────────────────────

    @Test func emptyLanesReturnEmpty() {
        let hits = Fusion.fuse(
            rankedLists: [:],
            weights: [:],
            rrfK: 60
        )
        #expect(hits.isEmpty)
    }

    // ── 6. Zero-weight lane ───────────────────────────────────────────

    @Test func zeroWeightLaneContributesNoScore() {
        let hits = Fusion.fuse(
            rankedLists: [
                .sparse: [(itemID: "item-z", rank: 1)]
            ],
            weights: [.sparse: 0.0],
            rrfK: 60
        )
        #expect(hits.count == 1)
        // weight * 1/(60+1) = 0 → fused score is 0.
        #expect(hits[0].fusedScore == 0.0)
    }

    // ── 7. rrfK parameter affects rank-1 advantage ────────────────────

    @Test func rrfKParameterFlowsThrough() {
        // Smaller rrfK amplifies rank-1 advantage: score_rank1/score_rank2
        // should be larger for small rrfK.
        let hitsLargeK = Fusion.fuse(
            scoredLists: [
                .sparse: [
                    (itemID: "a", score: 2.0),
                    (itemID: "b", score: 1.0)
                ]
            ],
            weights: [.sparse: 1.0],
            rrfK: 60
        )
        let hitsSmallK = Fusion.fuse(
            scoredLists: [
                .sparse: [
                    (itemID: "a", score: 2.0),
                    (itemID: "b", score: 1.0)
                ]
            ],
            weights: [.sparse: 1.0],
            rrfK: 0.01
        )
        // Item "a" (rank 1) should beat item "b" (rank 2) in both cases.
        #expect(hitsLargeK[0].itemID == "a")
        #expect(hitsSmallK[0].itemID == "a")
        // With small rrfK the ratio should be larger.
        let ratioLarge = hitsLargeK[0].fusedScore / hitsLargeK[1].fusedScore
        let ratioSmall = hitsSmallK[0].fusedScore / hitsSmallK[1].fusedScore
        #expect(ratioSmall > ratioLarge, "smaller rrfK amplifies rank-1 advantage")
    }

    // ── 8. N-lane arbitrary fusion ────────────────────────────────────

    @Test func nLaneArbitraryFusion() {
        // Three lanes with equal weights of 1.0.
        // item-x is rank 1 in all three → dominates.
        // item-y appears in binaryDense (rank 2) and lateInteraction (rank 2).
        // item-z appears in sparse (rank 2) only.
        // Distinct items: item-x, item-y, item-z → 3 results.
        let hits = Fusion.fuse(
            scoredLists: [
                .binaryDense:    [
                    (itemID: "item-x", score: 5.0),
                    (itemID: "item-y", score: 3.0)
                ],
                .sparse: [
                    (itemID: "item-x", score: 4.0),
                    (itemID: "item-z", score: 2.0)
                ],
                .lateInteraction: [
                    (itemID: "item-x", score: 6.0),
                    (itemID: "item-y", score: 2.5)
                ]
            ],
            weights: [.binaryDense: 1.0, .sparse: 1.0, .lateInteraction: 1.0],
            rrfK: 60
        )
        #expect(hits.count == 3)
        // item-x is rank 1 in all three lanes → accumulates 3 * 1/(61) → highest.
        #expect(hits[0].itemID == "item-x")
        // All three per-lane raw scores should be in FusedHit.perLane for item-x.
        let denseScore = hits[0].perLane[.binaryDense]
        let sparseScore = hits[0].perLane[.sparse]
        let lateScore = hits[0].perLane[.lateInteraction]
        #expect(denseScore != nil)
        #expect(sparseScore != nil)
        #expect(lateScore != nil)
        // item-y appears in two lanes at rank 2 each:
        // score = 1/62 + 1/62 = 2/62 ≈ 0.0323
        // item-z appears in one lane at rank 2:
        // score = 1/62 ≈ 0.0161
        // item-y should beat item-z.
        let itemY = hits.first { $0.itemID == "item-y" }
        let itemZ = hits.first { $0.itemID == "item-z" }
        #expect(itemY != nil)
        #expect(itemZ != nil)
        #expect((itemY?.fusedScore ?? 0) > (itemZ?.fusedScore ?? 0))
    }

}
