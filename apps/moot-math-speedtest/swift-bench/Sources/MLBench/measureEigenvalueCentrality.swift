// MLBench/measureEigenvalueCentrality.swift
//
// Times EigenvalueCentrality.compute.

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func measureEigenvalueCentrality(_ rng: inout SplitMix64SW, _ wu: UInt64, _ me: UInt64) -> [Measurement] {
    var out: [Measurement] = []
    for n in [50, 200, 1_000] {
        let adj = buildAdjacency(&rng, n: n)
        let t = timeLoop(warmupNs: wu, measureNs: me) { blackHole(EigenvalueCentrality.compute(adjacency: adj, maxIterations: 100, tolerance: 1e-6, estate: benchEstate, ts: 0)) }
        out.append(make("eigenvalue_centrality", "n=\(n)", t))
    }
    return out
}
