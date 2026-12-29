// RandomWalks+WalkWithRestart.swift
//
// The RowId walk with restart of `RandomWalks` (RandomWalks.swift).

import Foundation
import SubstrateTypes

extension RandomWalks {
    /// Random walk with restart aggregating visits by RowId. The live
    /// consumer is CognitionKit ExploratoryRecall.swift.
    /// Walk spec: cookbook § 7.4.
    ///
    /// Takes a `[RowId: [RowId]]` adjacency rather than the indexed form
    /// because the cognition tier works in RowId space, not in
    /// densely-numbered graph nodes.
    ///
    /// Returns a dictionary mapping visited RowIds to visit counts.
    public static func walkWithRestart(
        seed: RowId,
        steps: Int,
        restartProbability: Float32,
        rngSeed: UInt64,
        adjacency: [RowId: [RowId]]
    ) -> [RowId: Int] {
        precondition(steps >= 1, "steps must be at least 1")
        precondition(restartProbability >= 0 && restartProbability < 1,
                     "restartProbability must be in [0, 1)")
        var rng = SplitMix64(seed: rngSeed)
        var visits: [RowId: Int] = [:]
        var current = seed
        for _ in 0..<steps {
            visits[current, default: 0] += 1
            let restart = uniform01(&rng) < Double(restartProbability)
            if restart {
                current = seed
            } else if let neighbors = adjacency[current], !neighbors.isEmpty {
                let idx = Int(rng.next() % UInt64(neighbors.count))
                current = neighbors[idx]
            } else {
                current = seed  // dead end ⇒ restart
            }
        }
        return visits
    }
}
