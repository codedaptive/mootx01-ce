// RecallFrameTuning.swift
//
// The fusion, rerank and paging knobs of `hybridRecall` (HybridRecall.swift).

import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import SubstrateML

/// Hybrid recall tuning knobs. Knobs per spec B-6; defaults per
/// NEURONKIT_INTERFACE `RecallFrameTuning`: `bm25Weight` (0.3),
/// `vectorWeight` (0.7), `rrfK` (60), `mmrLambda` (0.7). `pageSize`
/// matches LocusKit's `RecallStream.defaultPageSize` (50).
///
/// The fusion weights are passed through the RRF math even though
/// today the verb returns a single fused list (see HybridRecall.swift's header). They
/// are preserved so that the day the estate surface exposes separate
/// lexical and semantic lists, callers already have the knobs and
/// recorded defaults.
public struct RecallFrameTuning: Sendable, Equatable {

    /// Weight applied to the BM25 path during RRF fusion. Default 0.3.
    public let bm25Weight: Float

    /// Weight applied to the vector path during RRF fusion. Default 0.7.
    public let vectorWeight: Float

    /// RRF damping constant (k). Default 60.
    public let rrfK: Int

    /// MMR diversity / relevance trade-off (λ). Default 0.7.
    /// Higher values favour relevance; lower values favour diversity.
    public let mmrLambda: Float

    /// Page size for the emitted `RecallStream`. Matches LocusKit's
    /// 50-row default so callers see consistent page granularity
    /// across substrate and reasoning layers.
    public let pageSize: Int

    /// ADR-027 D3: when true, two candidates whose `parentNodeId` is the
    /// same container score 1.0 in the MMR similarity before any shingle
    /// compare. `hybridRecall` turns it on when the estate preference
    /// `chest_recall_diversity` reads on; a caller sets it to force it.
    public let chestDiversity: Bool

    public init(
        bm25Weight: Float = 0.3,
        vectorWeight: Float = 0.7,
        rrfK: Int = 60,
        mmrLambda: Float = 0.7,
        pageSize: Int = 50,
        chestDiversity: Bool = false
    ) {
        self.bm25Weight = bm25Weight
        self.vectorWeight = vectorWeight
        self.rrfK = rrfK
        self.mmrLambda = mmrLambda
        self.pageSize = pageSize
        self.chestDiversity = chestDiversity
    }

    /// Default tuning (k = 60, λ = 0.7, page size 50).
    public static let `default` = RecallFrameTuning()
}
