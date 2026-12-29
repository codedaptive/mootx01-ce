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
    // MARK: - RRF fusion helpers

    /// Reciprocal Rank Fusion over N ranked lists — the single fusion primitive.
    ///
    /// Formula: `rrfScore(id) = Σ_L 1 / (k + rank_of_id_in_L)` where rank is the
    /// 0-based position of `id` in list `L` (so the `+ 1` in the denominator makes
    /// the first position 1-based). A list that does not contain `id` contributes
    /// nothing for that id. Each input list is an INDEPENDENT VOTER: an id present
    /// in more lists accrues more reciprocal-rank mass, so a candidate surfaced by
    /// multiple signals ranks at or above one surfaced by a single signal (the
    /// consensus property). Tie-break: content-derived key from `contentKeyMap`
    /// (drawer content text, which is stable across replay runs), falling back to
    /// the id string for items not in the map. Never UUID-only: drawer UUIDs are
    /// minted fresh on each estate import and produce non-deterministic orderings
    /// across runs for equal-score candidates at the K boundary.
    ///
    /// This is the single N-way RRF primitive the corpusOnly (2-list) and hybrid
    /// (3-list) lanes call directly, so the RRF math has exactly one implementation.
    /// At N=1 (one input list) the result is that list's ids re-sorted by their
    /// reciprocal-rank score — order-preserving for a list already in rank order,
    /// which leaves the single-signal/single-lane path's order unchanged.
    ///
    /// ## Signed per-list weights
    ///
    /// Each input list `L` carries a signed weight `w_L` so a `RecallShape` can
    /// steer fusion: `fused(id) = Σ_L w_L · 1/(k + rank_L(id) + 1)`.
    ///
    ///   - `w == 1.0` — neutral. The list votes at full strength. When EVERY list
    ///     weight is `1.0` the per-id sum equals the unweighted formula EXACTLY, so
    ///     a nil/absent shape is byte-identical to the unweighted fusion (the
    ///     back-compat contract; proven by test).
    ///   - `w == 0`   — EXCLUDE. The list contributes nothing to the per-id sum;
    ///     its votes are dropped as if it had not run. An id surfaced ONLY by an
    ///     excluded list accrues zero mass and so does not survive (no other list
    ///     ranks it) — exclusion drops a lane's votes.
    ///   - `w < 0`    — SUPPRESS. The list's reciprocal-rank mass is SUBTRACTED, so
    ///     a candidate this list ranks HIGH (large `1/(k+rank+1)`) is DEMOTED by a
    ///     correspondingly large negative term. A candidate also surfaced by a
    ///     positive-weight list nets the two; one surfaced ONLY by a suppressing
    ///     list ends with negative mass and sinks below every positively-fused id.
    ///
    /// `weights.count` must equal `lists.count`; a list whose weight is omitted
    /// (when `weights` is the default empty array) is treated as `1.0`. The score
    /// accumulator stays `Double` for the same numerical path as the unweighted sum; the only
    /// change at all-1.0 is multiplying each term by exactly `1.0`.
    ///
    /// - Parameters:
    ///   - lists: The ranked lists to fuse, each `(id, score)` already sorted
    ///            descending. Empty lists are skipped. The per-list `score` is
    ///            NOT read — RRF is rank-based — only the position matters.
    ///   - weights: Signed per-list weights, aligned by index to `lists`. Empty
    ///            (the default) means every list weighs `1.0` — the unweighted
    ///            formula. A non-empty array MUST match `lists.count`.
    ///   - k: RRF smoothing constant. 60 is the Robertson et al. recommendation.
    ///   - limit: Maximum results to return.
    ///   - contentKeyMap: Map from item id to a content-derived stable key used as the
    ///            sort tiebreak. Callers supply drawer content text (deterministic for a
    ///            given seed) so the tiebreak is run-stable. The hybrid lane builds this
    ///            map from the locus lane's ranked rows PLUS a frame-matched `.full` load
    ///            of every other BM25/vector candidate. Items absent from the map (a
    ///            frame-excluded candidate, a failed load) fall back to their id string.
    /// Deterministic sort key for a fusion tiebreak.
    ///
    /// Drawer `content` is EMPTY on the recall path: `RecallFrame` defaults to
    /// `.structured` hydration, which reads no blobs. The content maps are built
    /// from those rows, so the key EXISTS with value `""` — treat an empty key as
    /// absent and fall back to the id, which is unique, so the comparator is a
    /// total order. Content wins wherever it IS populated (replay determinism
    /// across imports).
    @inline(__always)
    internal static func tiebreakKey(_ content: String?, _ id: String) -> String {
        guard let content, !content.isEmpty else { return id }
        return content
    }
}
