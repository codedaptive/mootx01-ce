// RandomWalks+Sampling.swift
//
// Weighted and uniform sampling of `RandomWalks` (RandomWalks.swift).

import Foundation
import SubstrateTypes

extension RandomWalks {
    /// Sample a neighbor proportional to edge weight.
    ///
    /// Precondition: `neighbors` must be non-empty. An empty list has no
    /// valid selection and indicates a logic error at the call site.
    /// Non-negative weight invariant is enforced by `walk()`'s Markov
    /// kernel validation; callers that bypass `walk()` must guarantee it.
    @inlinable
    public static func sampleWeighted(
        _ neighbors: [(neighbor: Int, weight: Double)],
        rng: inout SplitMix64
    ) -> Int {
        precondition(!neighbors.isEmpty,
                     "sampleWeighted requires a non-empty neighbor list")
        var total = 0.0
        for (_, w) in neighbors { if w > 0 { total += w } }
        if total <= 0.0 {
            // Uniform fallback.
            let idx = Int(rng.next() % UInt64(neighbors.count))
            return neighbors[idx].neighbor
        }
        let pick = uniform01(&rng) * total
        var acc = 0.0
        for (j, w) in neighbors {
            if w > 0 {
                acc += w
                if pick <= acc { return j }
            }
        }
        return neighbors.last!.neighbor   // fallback for FP edge case
    }

    /// Uniform double in [0, 1): the high 53 bits of a u64, scaled.
    /// The construction is fixed so the stream reproduces exactly.
    @inlinable
    public static func uniform01(_ rng: inout SplitMix64) -> Double {
        let bits = rng.next() >> 11    // 53 high bits
        return Double(bits) * (1.0 / Double(1 << 53))
    }
}
