// RecallSignal.swift
//
// Part of the PLAN stage of the union-best recall; RecallFetchPlan.swift's
// header gives what the plan decides and why.

import Foundation
import LocusKit
import SynapseKit

/// One signal of the needs table. The first six are the candidate-supply
/// lanes (`locus` is the frame scan, `fingerprint` the structural Lane B
/// probe, `graph` the tunnel expansion); `matrix`, `graphScore` and
/// `preference` are the cold-path columns; `span` and `cross` the encoder
/// columns; `ratings` the tournament ratings; `bodies` the content reads.
enum RecallSignal: String, CaseIterable, Sendable, Hashable {
    case locus, bm25, hamming, dense, fingerprint, graph
    case matrix, graphScore, preference, span, cross, ratings, bodies

    /// The `RecallCandidateBuffer.laneRankKeys` entry a proposing lane writes
    /// its ranks under. The fingerprint lane merges into the Hamming list, so
    /// it ranks under `hamming`. Nil for the non-proposing signals.
    var laneRankKey: String? {
        switch self {
        case .locus: return "locus"
        case .bm25: return "bm25"
        case .hamming, .fingerprint: return "hamming"
        case .dense: return "dense"
        case .graph: return "graph"
        case .matrix, .graphScore, .preference, .span, .cross, .ratings, .bodies: return nil
        }
    }
}
