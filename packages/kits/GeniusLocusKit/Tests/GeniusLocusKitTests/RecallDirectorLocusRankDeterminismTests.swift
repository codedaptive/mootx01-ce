// RecallDirectorLocusRankDeterminismTests.swift
// RecallDirectorLocusRankDeterminismTests: locus rank determinism.

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import SubstrateTypes
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// MARK: - Locus rank determinism

/// Verifies that `GeniusLocusKit.stableLocusRankList` assigns rank-linear
/// scores by (eventTime DESC, content DESC), not by input-array position.
///
/// Regression test for batch replay locus-lane drift:
/// when drawers share one timestamp (common in batch imports), BitmapEvaluator's
/// sort had no stable tiebreak, so the order the drawers arrived in `locusRows` was
/// undefined across runs. `stableLocusRankList` re-sorts by corpus-derived fields:
/// `eventTime` (deterministic per seed), then `content` (verbatim text, deterministic
/// fallback for records sharing one event_time). `Drawer.id` (UUID) is minted fresh
/// on each import — it is NOT stable across runs and must NOT be used as a tiebreak.
@Suite("Locus rank determinism", .scratchDirectory)
struct RecallDirectorLocusRankDeterminismTests {

    private func makeDrawer(id: String, content: String = "test", filedAt: Date) -> LocusKit.Drawer {
        Drawer(
            id: id, content: content, parentNodeId: "p",
            addedBy: "test", filedAt: filedAt, embeddingModelID: "m"
        )
    }

    /// stableLocusRankList must produce the same (id, score) list regardless
    /// of input order when two drawers share the same filedAt and eventTime.
    /// The deterministic tiebreak is content DESC.
    @Test
    func stableLocusRankListIsOrderIndependentForEqualFiledAt() {
        let t = Date(timeIntervalSinceReferenceDate: 1_000_000)
        // "aaa" < "zzz" — the higher-content drawer must rank first.
        // id (UUID) is random per import — it is NOT the tiebreak.
        let dLow  = makeDrawer(id: "any-a", content: "aaa content", filedAt: t)
        let dHigh = makeDrawer(id: "any-b", content: "zzz content", filedAt: t)
        let k = 2

        let r1 = GeniusLocusKit.stableLocusRankList(rows: [dLow, dHigh],  frontierK: k)
        let r2 = GeniusLocusKit.stableLocusRankList(rows: [dHigh, dLow], frontierK: k)

        #expect(r1.map(\.id) == r2.map(\.id),
                "locus rank id order must be stable regardless of input order for equal filedAt")
        #expect(r1.map(\.score) == r2.map(\.score),
                "locus rank scores must be stable regardless of input order for equal filedAt")

        // The drawer with the lexicographically higher content must occupy rank 0 (highest score).
        #expect(r1.first?.id == dHigh.id,
                "higher-content drawer must be rank 0 when filedAt and eventTime are tied")
        let highScore = r1.first(where: { $0.id == dHigh.id })?.score ?? -1
        let lowScore  = r1.first(where: { $0.id == dLow.id  })?.score ?? -1
        #expect(highScore > lowScore,
                "higher-content drawer must score higher than lower-content drawer when filedAt and eventTime are tied")
    }

    /// stableLocusRankList must still rank by eventTime DESC when timestamps
    /// differ. `makeDrawer` leaves eventTime equal to filedAt, so the newer
    /// filedAt is the newer eventTime.
    @Test
    func stableLocusRankListRanksByEventTimeDescFirst() {
        let t1 = Date(timeIntervalSinceReferenceDate: 1_000_000)
        let t2 = Date(timeIntervalSinceReferenceDate: 2_000_000)  // newer
        let dOld = makeDrawer(id: "any-a", content: "test", filedAt: t1)
        let dNew = makeDrawer(id: "any-b", content: "test", filedAt: t2)
        let k = 2

        // dNew is newer (higher eventTime) so it must rank first regardless of content.
        let r = GeniusLocusKit.stableLocusRankList(rows: [dOld, dNew], frontierK: k)

        #expect(r.first?.id == dNew.id,
                "newer-eventTime drawer must rank first regardless of content order")
    }

    /// Verifies that frontierK capping happens AFTER the sort, not before.
    /// When more rows than frontierK are supplied in an arbitrary order, the
    /// returned list must be the top frontierK from the sorted ordering — not
    /// the top frontierK from the delivery order (which varies between runs).
    @Test
    func stableLocusRankListCapsToFrontierKAfterSort() {
        let t = Date(timeIntervalSinceReferenceDate: 1_000_000)
        // Three drawers with equal filedAt; content is the tiebreak.
        // "zzz" > "bbb" > "aaa" so sorted order is dHigh, dMid, dLow.
        let dLow  = makeDrawer(id: "any-a", content: "aaa", filedAt: t)
        let dMid  = makeDrawer(id: "any-b", content: "bbb", filedAt: t)
        let dHigh = makeDrawer(id: "any-c", content: "zzz", filedAt: t)
        // k=2 with 3 inputs: if prefix runs before sort, which 2 survive depends on
        // delivery order; if prefix runs after sort, always dHigh and dMid survive.
        let r = GeniusLocusKit.stableLocusRankList(rows: [dLow, dHigh, dMid], frontierK: 2)

        #expect(r.count == 2, "must return exactly frontierK results")
        #expect(r.first?.id == dHigh.id,
                "highest-content drawer must be rank 0 after sort-then-cap")
        #expect(r.last?.id == dMid.id,
                "middle-content drawer must be rank 1 after sort-then-cap")
    }

    /// The locus ramp divides by the frontier size, not by the slice length:
    /// three rows at frontierK 64 score 1.0, 63/64, 62/64 (each exact in
    /// Float), never 1, 2/3, 1/3. Twin of Rust
    /// `locus_rank_score_divides_by_frontier_k_not_slice_length`.
    @Test
    func locusRankScoreDividesByFrontierKNotSliceLength() {
        let sliceLen = 3
        let scores = (0..<sliceLen).map { GeniusLocusKit.locusRankScore(rank: $0, frontierK: 64) }
        #expect(scores == [1.0, 0.984375, 0.96875])
        // The slice-length ramp: a different shape, not a constant multiple.
        let bySlice = (0..<sliceLen).map { Float(sliceLen - $0) / Float(sliceLen) }
        #expect(scores != bySlice)
        // Total on the inputs the clamps cover.
        #expect(GeniusLocusKit.locusRankScore(rank: 0, frontierK: 0) == 0)
        #expect(GeniusLocusKit.locusRankScore(rank: 5, frontierK: 4) == 0)
    }
}
