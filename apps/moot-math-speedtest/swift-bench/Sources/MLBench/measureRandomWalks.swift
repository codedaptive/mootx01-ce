// MLBench/measureRandomWalks.swift
//
// Times RandomWalks.walk.

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func measureRandomWalks(_ rng: inout SplitMix64SW, _ wu: UInt64, _ me: UInt64) -> [Measurement] {
    var out: [Measurement] = []
    for n in [100, 1_000, 10_000] {
        let adj = buildAdjacency(&rng, n: n)
        for length in [50, 200] {
            let t = timeLoop(warmupNs: wu, measureNs: me) {
                blackHole(RandomWalks.walk(adjacency: adj, start: 0, length: length, restartProb: 0.15, seed: DEFAULT_SEED))
            }
            out.append(make("random_walks_walk", "n=\(n),length=\(length)", t))
        }
    }
    return out
}
