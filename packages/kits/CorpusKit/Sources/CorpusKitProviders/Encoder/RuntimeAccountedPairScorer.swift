// RuntimeAccountedPairScorer.swift
//
// The runtime-accounted lifetime wrapper of a loaded pair scorer.

import Foundation
import CorpusKit

/// Lifetime wrapper for a loaded pair scorer; ranking behavior is unchanged.
struct RuntimeAccountedPairScorer: PairScorer {
    let base: any PairScorer
    private let allocation: RuntimeModelAllocationLease

    init(_ base: any PairScorer, allocation: RuntimeModelAllocationLease) {
        self.base = base
        self.allocation = allocation
    }

    var profile: CrossEncoderProfile { base.profile }
    var backend: String { base.backend }
    var deadReason: String? { base.deadReason }
    func score(query: String, spans: [String]) async throws -> [Float] {
        try await base.score(query: query, spans: spans)
    }
    func computePlacement() async -> ComputePlacement? { await base.computePlacement() }
    func reattemptEngine() async { await base.reattemptEngine() }
}
