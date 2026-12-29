// MLBench/buildAdjacency.swift
//
// A random weighted adjacency list for the graph algorithms.

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func buildAdjacency(_ rng: inout SplitMix64SW, n: Int) -> [[(neighbor: Int, weight: Double)]] {
    var adj: [[(neighbor: Int, weight: Double)]] = []
    for i in 0..<n {
        let ec = 3 + Int(rng.next() % 4)
        var edges: [(neighbor: Int, weight: Double)] = []
        for _ in 0..<ec {
            let dst = (Int(truncatingIfNeeded: rng.next() % UInt64(n)))
            let w = 0.1 + rng.nextF64() * 5.0
            if dst != i { edges.append((neighbor: dst, weight: w)) }
        }
        adj.append(edges)
    }
    return adj
}
