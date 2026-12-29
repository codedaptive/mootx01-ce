import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    // MARK: - Locus rank helpers

    /// Converts a slice of locus rows into a ranked (id, score) list.
    ///
    /// Sorts by (eventTime DESC, content DESC) before assigning rank-linear
    /// scores so the output is identical regardless of the order the upstream
    /// BitmapEvaluator scan delivered the rows. `filedAt` never orders.
    ///
    /// Key rationale: in batch imports all drawers share one `filedAt` (the
    /// import wall-clock). `eventTime` is the corpus event date — a
    /// deterministic, seed-derived value stable across runs. `content` is the
    /// verbatim text, the final fallback for records that also share one
    /// `eventTime` (e.g. contradiction pairs). `Drawer.id` is a UUID minted
    /// fresh on each import and must NOT be used as a tiebreak — it varies
    /// across runs and amplifies rather than suppresses locus drift.
    ///
    /// - Parameters:
    ///   - rows: Full uncapped locus candidate set. Sorting and capping to `frontierK`
    ///     both happen inside this function so the selected subset is always drawn from
    ///     a deterministically-ordered collection, regardless of BitmapEvaluator's
    ///     delivery order.
    ///   - frontierK: The frontier size; only the top `frontierK` rows after sorting
    ///     are scored and returned.
    /// - Returns: Tuples of (drawer id, score) ordered by rank (rank 0 first).
    internal static func stableLocusRankList(
        rows: [LocusKit.Drawer], frontierK: Int
    ) -> [(id: String, score: Float)] {
        // Event time, then content (ruling 2026-09-28): saved time never orders.
        let sorted = rows.sorted {
            if $0.eventTime != $1.eventTime { return $0.eventTime > $1.eventTime }
            return $0.content > $1.content
        }
        // Cap AFTER sort: prefix on an unsorted set selects a subset by delivery
        // order rather than by the (eventTime, content) key.
        return sorted.prefix(frontierK).enumerated().map { idx, d in
            (id: d.id, score: locusRankScore(rank: idx, frontierK: frontierK))
        }
    }

    /// The locus lane's rank-normalised score: `(frontierK - rank) / frontierK`,
    /// so rank 0 scores 1.0 and each later rank steps down by `1 / frontierK`.
    ///
    /// This is the one definition of the locus ramp. The hybrid path
    /// (`stableLocusRankList`) and the unionBest locus supply both call it.
    /// The divisor is the frontier size, never the number of rows actually admitted: a slice
    /// shorter than `frontierK` keeps the same per-rank step as a full one, so
    /// the ramp is a property of the plan, not of the estate's size. `rank` is
    /// always below `frontierK` (the slice is capped to `frontierK` after the
    /// stable sort); the clamps keep the function total.
    ///
    /// - Parameters:
    ///   - rank: Zero-based position in the stable-sorted locus slice.
    ///   - frontierK: The plan's frontier size.
    /// - Returns: The rank-normalised locus score in `[0, 1]`.
    internal static func locusRankScore(rank: Int, frontierK: Int) -> Float {
        Float(max(frontierK - rank, 0)) / Float(max(frontierK, 1))
    }
}
