// RecallFetchKey.swift
//
// Part of the PLAN stage of the union-best recall; RecallFetchPlan.swift's
// header gives what the plan decides and why.

import Foundation
import LocusKit
import SynapseKit

/// The identity of a fetch: two calls whose keys are equal read the same
/// lanes over the same rows, so the second can reuse the first's
/// `RecallFetched`.
struct RecallFetchKey: Hashable, Sendable {
    let estate: UUID
    let queryText: String
    /// The frame's canonical description: filter chain, hydration, page
    /// limit, ordering and as-of (every field but the trace limit, which
    /// never reaches the lanes).
    let frame: String
    /// Every lane's depth is frontierK, except the BM25 lane (`lexicalDepth`)
    /// and the graph expansion (its own cap).
    let frontierK: Int
    /// The BM25 lane's list cap (`RecallSettings.bm25ListCap`): the recall
    /// effort level's cap, or frontierK when that is deeper. The lexical
    /// read is the same at every cap; the list cut, the buffer and the pool
    /// are not.
    let bm25ListCap: Int
    /// The Shape's binary and float metrics (the Hamming and dense reads).
    let binaryMetric: String
    let floatMetric: String
    /// The dense lanes the Shape inverts (they read the farthest list).
    let antiSimilarLanes: [String]
    /// The resolved `dense:<modelID>` lane weights the request names (the
    /// Shape's over the provisioned defaults; an unnamed signal weighs 1.0):
    /// the dense consensus fold, and with it the dense list's order and the
    /// pool, depend on them.
    let denseWeights: [String: Float]
    /// The coordinator's lexical depth (`GeniusLocusKit.lexicalDepth`): how
    /// deep the lexical read goes, so a fetch read at one depth never serves
    /// a call at another.
    let lexicalDepth: Int

    /// The key of `request` at `frontierK`, `bm25ListCap` and `lexicalDepth`
    /// on `estate`; `laneWeights` is the request's explicit lane-weight table
    /// (Shape keys over provisioned keys), of which the `dense:` entries
    /// enter the key.
    init(estate: UUID, request: GLKRecallRequest, frontierK: Int, bm25ListCap: Int, lexicalDepth: Int,
         binaryMetric: DenseMetric, floatMetric: FloatMetric, laneWeights: [String: Float] = [:]) {
        self.estate = estate
        self.queryText = request.queryText ?? ""
        let f = request.frame
        self.frame = "\(f.filterChain)|\(f.hydrationLevel)|\(f.limit.map(String.init) ?? "nil")|\(f.ordering)|\(f.asOf.map { "\($0)" } ?? "nil")"
        self.frontierK = frontierK
        self.bm25ListCap = bm25ListCap
        self.binaryMetric = "\(binaryMetric)"
        self.floatMetric = "\(floatMetric)"
        self.antiSimilarLanes = (request.recallShape?.antiSimilarLanes ?? []).sorted()
        self.denseWeights = laneWeights.filter { $0.key.hasPrefix("dense:") }
        self.lexicalDepth = lexicalDepth
    }
}
