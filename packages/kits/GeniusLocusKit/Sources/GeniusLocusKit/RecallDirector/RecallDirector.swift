import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import LocusKit
import SubstrateML
import SynapseKit

/// The Recall Director — routes a `GLKRecallRequest` through the appropriate
/// lane and returns a fully scored `GLKRecallResult`.
///
/// Live lanes:
/// - `.locusOnly` — LocusKit bitmap-index scan.
/// - `.corpusOnly` — BM25 keyword + Hamming vector, fused via RRF.
/// - `.hybrid` — locus + BM25 + vector, fused via RRF.
/// - `.unionBest` — plan, fetch, compute, select: the multi-lane union
///   scored by the Ranker, with greedy MMR deduplication.
///
/// The director computes a `RecallPlan` before lane recall runs. The plan
/// captures the effective mode and the frontier-K value
/// (`min(max(limit * 4, 64), 256)`), which bounds the candidate pool each
/// lane contributes to the weighted score. The unionBest lexical lane is the
/// one lane that reads deeper than frontierK: its internal BM25 call runs at
/// the coordinator's `lexicalDepth` (`SpanRerankStage.lexicalDepth`, 1000 outside tests) so the span column's lexical rank
/// and the bm25 back-fill read the true lexical order to that depth, while
/// the lane proposes only its first frontierK rows.
public extension GeniusLocusKit {

    /// Graph/tunnel expansion caps. Per-source
    /// bounds one high-degree drawer's contribution; total bounds the whole
    /// lane's pool growth per call. Generous engineering defaults — a real
    /// association fan-out is single digits, so the caps only bite on
    /// adversarial or degenerate graphs. Tunable by ruling.
    static let graphExpansionPerSourceCap = 32
    static let graphExpansionTotalCap = 512
    /// The unionBest candidate pool's ceiling: a DENIAL-OF-SERVICE GUARD, not
    /// a ranking knob. The pool holds one slot per distinct candidate any lane
    /// proposed (GENIUSLOCUSKIT_SPEC § The Ranker, Rows); this bound exists
    /// only so a degenerate estate or a hostile shape cannot grow one recall's
    /// pool without limit. It must never bind in normal use: with frontierK
    /// clamped to at most 256, the widest pool any lane set proposes
    /// is 256 (locus) + 512 (`graphExpansionTotalCap`) + 1000
    /// (`SpanRerankStage.lexicalDepth`) + 1024 (Hamming, 4 × frontierK) +
    /// 1024 (fingerprint, 4 × frontierK) + 256 per dense signal: 5,864 at
    /// eight dense signals, so 65,536 leaves more than ten times that.
    /// Reaching it drops the excess deterministically and logs it
    /// (`RecallPoolAdmission`).
    static let recallPoolCeiling = 65_536
    /// Weight of the end-of-day tournament rating term in the matrixAware
    /// score: a small additive reward, `ratingWeight × rating`, per candidate
    /// that holds a `recall_ratings` row. Zero when no row exists, so a fresh
    /// estate scores byte-identically to one that has never run a tournament.
    static let ratingWeight: Float = 0.1
}
