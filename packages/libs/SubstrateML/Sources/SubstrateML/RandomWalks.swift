// RandomWalks.swift
//
// Random walks with restart on the estate graph, per cookbook § 7.4.
//
// `walk` operates over densely-indexed adjacency (used by NeuronKit's
// spreading_activation and the conformance harness). `walkWithRestart`
// operates in RowId space and is consumed by CognitionKit
// ExploratoryRecall.swift (walk spec: cookbook § 7.4).
//
// The substrate uses SplitMix64 as the random number generator
// (mirroring the test harness's deterministic PRNG); calls with
// the same `(adjacency, start, length, restartProb, seed)` produce
// the same walk.
//
// Markov kernel preconditions (enforced at entry of walk(); violations
// trigger precondition):
//   - Every neighbor index must be in [0, N) where N = adjacency.count.
//     An out-of-range index would crash on the next adjacency[current]
//     access.
//   - Every edge weight must be finite (no NaN, no Inf) and >= 0.
//     Non-finite or negative weights violate the stochastic kernel
//     definition (weights are relative probabilities).
//   - sampleWeighted() rejects an empty neighbor list — the caller
//     (walk()) guards this, but sampleWeighted is public and must be
//     safe to call independently.
//
// Cookbook references:
//   § 7.4   Random walks (the spec)
//   § 8.5   OR-reduction (downstream consumer for walk-aggregate fingerprints)

import Foundation
import SubstrateTypes

public enum RandomWalks {

    public typealias Adjacency = [[(neighbor: Int, weight: Double)]]

    public static let defaultRestartProb: Double = 0.15

    /// Run a single random walk. Returns the visited node indices
    /// including the start row. Length includes the start row;
    /// a walk of length 1 returns just `[start]`.
    public static func walk(
        adjacency: Adjacency,
        start: Int,
        length: Int,
        restartProb: Double = defaultRestartProb,
        seed: UInt64
    ) -> [Int] {
        precondition(start >= 0 && start < adjacency.count,
                     "start row out of range")
        precondition(length >= 1, "length must be at least 1")
        precondition(restartProb >= 0.0 && restartProb < 1.0,
                     "restartProb must be in [0, 1)")

        // Validate the Markov kernel: neighbor indices in [0, N) and
        // all edge weights finite and >= 0.
        let n = adjacency.count
        for (row, neighbors) in adjacency.enumerated() {
            for (edgeIdx, (neighbor, weight)) in neighbors.enumerated() {
                precondition(neighbor >= 0 && neighbor < n,
                             "adjacency[\(row)][\(edgeIdx)].neighbor \(neighbor) is out of range [0, \(n))")
                precondition(weight.isFinite,
                             "adjacency[\(row)][\(edgeIdx)].weight is not finite (\(weight))")
                precondition(weight >= 0.0,
                             "adjacency[\(row)][\(edgeIdx)].weight is negative (\(weight))")
            }
        }

        var rng = SplitMix64(seed: seed)
        var visited = [Int]()
        visited.reserveCapacity(length)
        var current = start
        for _ in 0..<length {
            visited.append(current)
            let next: Int
            if uniform01(&rng) < restartProb {
                next = start
            } else {
                let neighbors = adjacency[current]
                if neighbors.isEmpty {
                    next = start  // dead end ⇒ restart
                } else {
                    next = sampleWeighted(neighbors, rng: &rng)
                }
            }
            current = next
        }
        return visited
    }
}

// MARK: - Properties
//
//   deterministic:     same (adj, start, length, restartProb, seed)
//                      → same walk.
//   start-in-walk:     walk[0] == start always.
//   length-respected:  len(walk) == length always.
//   range-respected:   every walk[i] is a valid row index.
//   restart-correct:   restartProb = 0 produces a walk with no
//                      restarts (apart from dead-end fallbacks);
//                      restartProb close to 1 produces walks that
//                      almost always return to start.
//
// MARK: - Cookbook references
//   § 7.4  — random walks (the spec)
//   § 8.5  — OR-reduction (downstream consumer for walk-aggregate fingerprints)
