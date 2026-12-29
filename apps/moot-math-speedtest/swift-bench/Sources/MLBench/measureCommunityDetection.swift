// MLBench/measureCommunityDetection.swift
//
// Times CommunityDetection.detect.

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func measureCommunityDetection(_ rng: inout SplitMix64SW, _ wu: UInt64, _ me: UInt64) -> [Measurement] {
    var out: [Measurement] = []
    for n in [50, 200, 1_000] {
        let adj = buildAdjacency(&rng, n: n)
        let t = timeLoop(warmupNs: wu, measureNs: me) { blackHole(CommunityDetection.detect(adjacency: adj, maxPasses: 10, estate: benchEstate, ts: 0)) }
        out.append(make("community_detection", "n=\(n)", t))
    }
    return out
}
