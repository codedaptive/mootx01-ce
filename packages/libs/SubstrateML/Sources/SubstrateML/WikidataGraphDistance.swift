// WikidataGraphDistance.swift
//
// Part of lattice distance; the overview is in LatticeDistance.swift.

import Foundation
import SubstrateTypes

public enum WikidataGraphDistance {

    public static let maxDepth: Int = 4
    public static let normalizationScale: Double = 3.0

    /// BFS over the adjacency provider up to `maxDepth`. Returns
    /// the shortest path length, or nil if not reachable within
    /// the depth budget.
    public static func shortestPathLength(
        from a: UInt64, to b: UInt64,
        provider: WikidataAdjacencyProvider,
        maxDepth: Int = maxDepth
    ) -> Int? {
        if a == b { return 0 }
        var visited: Set<UInt64> = [a]
        var frontier: Set<UInt64> = [a]
        for depth in 1...maxDepth {
            var next: Set<UInt64> = []
            for node in frontier {
                for neighbor in provider.neighbors(of: node) {
                    if neighbor == b { return depth }
                    if !visited.contains(neighbor) {
                        visited.insert(neighbor)
                        next.insert(neighbor)
                    }
                }
            }
            if next.isEmpty { return nil }
            frontier = next
        }
        return nil
    }

    /// Normalized Wikidata graph distance, [0, 1].
    public static func distance(
        from a: UInt64, to b: UInt64,
        provider: WikidataAdjacencyProvider,
        maxDepth: Int = maxDepth
    ) -> Double {
        if a == 0 || b == 0 { return 1.0 }  // null Q-ID
        if a == b { return 0.0 }
        guard let pathLength = shortestPathLength(
            from: a, to: b, provider: provider, maxDepth: maxDepth) else {
            return 1.0
        }
        return 1.0 - exp(-Double(pathLength) / normalizationScale)
    }
}
