// ScoredLane.swift
//
// The optional scored second lane of `hybridRecall` (HybridRecall.swift).

import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import SubstrateML

/// The scored second lane of hybrid recall: a `GLKRecallRequest` in
/// `.unionBest` mode (BM25 + vector fusion — the same lane
/// `moot_memory_search` and PreciseRecall's coarse grab use). When
/// supplied, `hybridRecall` unions this lane's relevance-ordered hits
/// with the frame lane's rows (scored hits first, frame-only extras
/// after, deduplicated by id), so the reranker's semantic lane carries
/// genuine relevance instead of recency.
public struct ScoredLane: Sendable {
    /// The BASE recall frame for the scored search — the caller's kind
    /// filters WITHOUT any lexical cue predicate: the scored lane's
    /// purpose is reaching relevant rows that share no cue terms.
    public let frame: RecallFrame
    /// The raw query text driving BM25 + vector scoring.
    public let queryText: String
    /// Reward-cycle trace budget: the caller's FINAL result size, so the
    /// trace table records what the caller receives, not the wide pool
    /// (same rationale as PreciseRecall's traceLimit).
    public let traceLimit: Int

    /// Scoring strategy for the GLK query lane. Recipe callers keep the
    /// `.raw` merge by default; selected ARIA synthesis opts into the
    /// same query-aware matrix scoring used by `moot_memory_search`.
    public let scoring: GLKRecallScoring

    /// The door the composing recipe serves ("recall_shaped",
    /// "synthesize"): the scored request's `GLKRecallRequest.door`, so the
    /// trace rows and the developer signal log file name carry the recipe
    /// that asked, not the lane that answered. `nil` writes a NULL door.
    public let door: String?

    public init(
        frame: RecallFrame,
        queryText: String,
        traceLimit: Int,
        scoring: GLKRecallScoring = .raw,
        door: String? = nil
    ) {
        self.frame = frame
        self.queryText = queryText
        self.traceLimit = traceLimit
        self.scoring = scoring
        self.door = door
    }
}
