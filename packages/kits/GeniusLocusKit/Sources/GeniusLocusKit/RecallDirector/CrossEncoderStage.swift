// CrossEncoderStage.swift — GeniusLocusKit
//
// The retrieval-time cross-encoder stage: step 5.95 of
// `RecallDirector.recallUnionBest`, after every lane has filled the
// candidate buffer and before normalisation, the formula, the Ranker and
// the admission gate. The stage takes a POOL of frame-admissible rows from
// the buffer, scores (query, span) pairs for the first `head` of them with a
// pair classifier, and writes each scored row's best logit into the `cross`
// column. It reorders nothing and blends nothing: under a directive of
// `apply` the Ranker's `crossRerank` formula ranks scored rows by their logit
// above every unscored row (no reciprocal-rank fusion; the profile's `rrfK`
// is only copied into the strict-transcript receipt). The stage runs when
// the request carries `RerankDirective(action: .apply)`, under the developer
// signal log, or when the selected formula reads the column; an absent
// directive is bypass.
//
// The pool's order is the server's candidate pick (`RecallSettings`): `score`
// takes the rows by the buffer's raw score (`final` before normalisation),
// higher first, ties by id; `legacy` by each row's best rank in any lane,
// ties by id (rank 1 of every lane, then rank 2, and so on). Its size, the
// head and the spans are the server's recall effort level
// (`CrossEncoderEffort`), each replaced by the estate manifest key when
// present (`provisionedCrossEncoderLimits`).
//
// An apply with a packaged profile widens the lanes' presentation cut to the
// stage's pool before they run (the director raises the lane request's
// limit; frontierK is unchanged), and the caller's limit is re-applied after
// the Ranker. A bypass or an unknown profile never widens and is
// byte-identical to a request without a directive.
//
// This file holds the stage's constants and pool row. The pure parts sit
// beside it: the span selection (CrossEncoderStage+selectSpans.swift), the
// pool order (CrossEncoderStage+poolOrder.swift), the limits
// (CrossEncoderLimits.swift) and the report (CrossEncoderReport.swift).
// The classifier's logit is an atomic column of the recall rows
// (ruling 2026-09-29): it is fused into no other lane, and the Ranker's
// `crossRerank` formula ranks by it when a directive applies. The lifecycle
// (the scorer's check, load, idle release and retry, the manifest limits, the column scorer
// `scoreCrossColumn`) is in GeniusLocusKit+activateCrossEncoder.swift,
// GeniusLocusKit+releaseIdleCrossEncoders.swift and GeniusLocusKit+scoreCrossColumn.swift; the column stage is
// step 5.95 of `RecallDirector.recallUnionBest`.
//

import Foundation
import CorpusKit
import LocusKit

/// The stage's constants and pure functions.
public enum CrossEncoderStage {

    /// Degrade reasons (`CrossEncoderReport.reason` on `.degraded`).
    public enum Reason {
        /// This build carries no cross-encoder runtime (trait `CrossEncoder` off).
        public static let capabilityOff = "capability_off"
        /// The directive names a profile this build does not package.
        public static let profileUnknown = "profile_unknown"
        /// The model's files are missing or do not match their pinned hash:
        /// the lane is off until the model is installed (the check's log line
        /// says which).
        public static let modelUnavailable = "model_unavailable"
        /// The model's files are present but its load failed (out of memory,
        /// busy): this rerank is skipped and the load is retried later; the
        /// lane is not off.
        public static let temporarilyUnavailable = "temporarily_unavailable"
        /// The request carries no query text to pair spans with.
        public static let noQueryText = "no_query_text"
        /// The scorer threw while scoring; the cross column stays unscored.
        public static let scorerFailed = "scorer_failed"
        /// The request's lane scores no cross column (hybrid, corpus-only,
        /// locus-only); only the unionBest lane does.
        public static let laneUnsupported = "lane_unsupported"
    }

    /// The `degradedStages` entry every degraded apply appends.
    public static let degradedStage = "recall.cross_encoder_degraded"

    /// One frame-admissible buffer row the pool may take.
    public struct PoolRow: Sendable, Equatable {
        /// The row's id.
        public let id: String
        /// The row's 1-based rank in each lane that listed it (lanes keyed
        /// by `laneRankKeys`; an unlisted lane is absent or 0).
        public let laneRanks: [String: Int]
        /// The buffer's raw score (`final` before normalisation).
        public let raw: Float

        public init(id: String, laneRanks: [String: Int], raw: Float) {
            self.id = id
            self.laneRanks = laneRanks
            self.raw = raw
        }

        /// The best (lowest) positive lane rank, or `Int.max` when no lane
        /// listed the row.
        public var bestLaneRank: Int {
            laneRanks.values.filter { $0 > 0 }.min() ?? Int.max
        }
    }
}
