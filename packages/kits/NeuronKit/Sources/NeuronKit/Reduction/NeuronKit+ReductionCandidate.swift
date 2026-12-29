// NeuronKit+ReductionCandidate.swift
//
// One candidate the reduction signals of `NeuronKit.ReductionSignal` (ReductionSignals.swift) score.

import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import SubstrateML

extension NeuronKit {
    /// One candidate handed to the reduction signals: the dense recall signal
    /// (`score`) plus the hydrated content and the lattice anchor. Built from a
    /// GLK `RecallHit` by `from(hit:coarseRank:nodeNames:)`. The `coarseRank` is the
    /// candidate's 0-based position in the coarse-grab pool — the last-resort
    /// tie-break after content lexicographic order (equal-precision candidates
    /// are ordered by content string first, coarse rank second).
    /// Not `Equatable`: the embedded `RecallScoreVector` is `Sendable` but not
    /// `Equatable`, and candidates are compared by `id` where identity is needed.
    public struct ReductionCandidate: Sendable {
        /// The drawer's stable row id.
        public let id: String
        /// The drawer's content (empty when the hit was not hydrated).
        public let content: String
        /// The room's display name, resolved from the drawer's parentNodeId through
        /// the node tree (`""` when the hit is unhydrated or the node is unknown).
        public let room: String
        /// The dense per-lane recall signal carried from GLK: integer
        /// Hamming distance, per-lane bm25/vector/coOccurrence, final fused score.
        public let score: RecallScoreVector
        /// The candidate's UDC lattice code (`""` when unanchored).
        public let udcCode: String
        /// The candidate's Wikidata Q-ID (`""` when the drawer carries none).
        /// The second half of the §8.3 lattice anchor — the `lattice` signal
        /// measures Q-ID graph distance over the pinned QIDClosure edges.
        public let qid: String
        /// The candidate's optional UDC facet expression.
        public let udcFacets: String?
        /// The candidate's 0-based rank in the coarse-grab pool. The
        /// deterministic tie-break key for the bounded reduce.
        public let coarseRank: Int
        /// The candidate's event time (when the recorded thing happened/was
        /// authored), or `nil` when the hit carried no structured drawer. Read
        /// BODY-FREE: `eventTime` is a structured column preserved at the
        /// `.bitmapOnly` hydration the precise pool loads at. Note: the
        /// per-candidate `.temporalState` scorer uses `isCurrentlyBelieved`,
        /// not `eventTime` — event-time recency is a relative (pool-wide)
        /// comparison and is not used as a per-candidate signal term.
        public let eventTime: Date?
        /// The drawer's filed-at instant (when it was written). Paired with
        /// `eventTime` so date-seeking recall can distinguish REAL-dated
        /// memories (eventTime != filedAt: a two-clock backfilled event) from
        /// streaming captures (identical clocks). nil when unhydrated.
        public let filedAt: Date?
        /// Whether the candidate is in a currently-believed state (drawer state
        /// Cluster A: active/pending/contested/accepted) versus a superseded or
        /// terminal one. Read BODY-FREE from the drawer's adjective state
        /// bitmap. The temporal signal prefers a currently-believed record over
        /// a superseded one — the structural, dream-independent half of T3.
        public let isCurrentlyBelieved: Bool
        /// The composition precision score assigned during the weighted-sum fold
        /// (the re-rank step of `reduce` / `reduceLate`). Populated by the
        /// reduction composition fold and carried on each returned candidate so
        /// callers (e.g. `PreciseRecall`) can surface the COMPOSITION score, not
        /// the coarse fusion score (`score.final`), as the `PreciseMatch.score`.
        /// Discrimination classification should run over precision scores, not
        /// coarse scores, so that "high — clear top result" reflects the
        /// re-rank's correctness.
        /// Defaults to 0 when a candidate has not been scored by a composition
        /// (e.g. when building from a raw hit before the reduce step).
        public let precisionScore: Double

        /// Memberwise initializer.
        public init(
            id: String, content: String, room: String,
            score: RecallScoreVector, udcCode: String, qid: String = "",
            udcFacets: String?,
            coarseRank: Int, eventTime: Date? = nil, filedAt: Date? = nil,
            isCurrentlyBelieved: Bool = true,
            precisionScore: Double = 0
        ) {
            self.id = id
            self.content = content
            self.room = room
            self.score = score
            self.udcCode = udcCode
            self.qid = qid
            self.udcFacets = udcFacets
            self.coarseRank = coarseRank
            self.eventTime = eventTime
            self.filedAt = filedAt
            self.isCurrentlyBelieved = isCurrentlyBelieved
            self.precisionScore = precisionScore
        }

        /// Build a reduction candidate from a GLK recall hit at coarse-pool
        /// position `coarseRank`. An unhydrated hit (no drawer) yields empty
        /// content and an unanchored lattice — those candidates score the
        /// content/lattice signals at the neutral floor and sort by the dense
        /// lanes alone. The structured temporal fields (`eventTime`, the state
        /// cluster) come from the drawer's BODY-FREE columns, preserved at the
        /// `.bitmapOnly` hydration the precise pool loads at, so they are
        /// available even on an unhydrated (body-free) candidate.
        ///
        /// `room` is the room's DISPLAY NAME, never the raw node id: the drawer's
        /// `parentNodeId` is looked up in `nodeNames` (node id -> wing and room
        /// display names, the map `GeniusLocusKit.resolveNodeNames` returns). A
        /// node id the map does not hold, and an unhydrated hit, both yield `""`.
        public static func from(
            hit: RecallHit,
            coarseRank: Int,
            nodeNames: [String: (wing: String, room: String)]
        ) -> ReductionCandidate {
            ReductionCandidate(
                id: hit.id,
                content: hit.drawer?.content ?? "",
                room: hit.drawer.flatMap { nodeNames[$0.parentNodeId]?.room } ?? "",
                score: hit.score,
                udcCode: hit.drawer?.udcCode ?? "",
                qid: hit.drawer?.wikidataQID ?? "",
                udcFacets: hit.drawer?.udcFacets,
                coarseRank: coarseRank,
                eventTime: hit.drawer?.eventTime,
                filedAt: hit.drawer?.filedAt,
                isCurrentlyBelieved: hit.drawer?.state.isClusterA ?? true)
        }
    }
}
