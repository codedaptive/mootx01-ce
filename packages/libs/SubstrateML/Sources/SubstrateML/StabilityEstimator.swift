// StabilityEstimator.swift
//
// Part of bounded Formal Concept Analysis; the overview is in FormalConceptAnalysis.swift.

import Foundation
import SubstrateTypes

// MARK: - Stability Estimator

/// Sampled approximation of Kuznetsov stability for one formal concept.
///
/// Exact Kuznetsov stability enumerates all subsets of the extent —
/// exponential in extent size. This estimator draws `budget` independent
/// Bernoulli(p=0.5) samples and counts the fraction that reproduce the
/// concept's original intent when the closure is recomputed over the
/// sampled subset. Bernoulli p=0.5 is simpler than fixed-size
/// sample-without-replacement: no edge cases around empty or full
/// draws, and both outcomes are valid inputs to the closure operator.
///
/// Properties:
///   - **Bounded**: O(budget × |extent|) per concept.
///   - **Deterministic**: same (concept, context, budget, seed) → same
///     output across runs.
///   - **Bounded approximation**: not exact Kuznetsov stability and
///     never exact subset enumeration. See docs/reference/SUBSTRATEML_SPEC.md § 5.21.
public enum StabilityEstimator {

    /// Estimate the sampled stability of `concept` in `context`.
    ///
    /// For each of `budget` iterations: draw a Bernoulli(p=0.5) subset
    /// of `concept.extent` (each row independently included when the
    /// low bit of the next SplitMix64 word is 1), compute
    /// `context.intent(of: subset)`, and count the fraction equal to
    /// `concept.intent`.
    ///
    /// The per-concept RNG seed is `seed ^ FNV.hash64(canonicalKey)`,
    /// giving each concept its own deterministic stream while keeping
    /// the relationship between seed and output uniform — the same
    /// mixing convention as `FloatSimHash` and `RandomWalks`.
    ///
    /// - Parameters:
    ///   - concept: the concept whose stability to estimate.
    ///   - context: the context the concept was mined from.
    ///   - budget: number of Bernoulli samples. Returns `0.0` when ≤ 0.
    ///   - seed: caller-supplied base seed. Canonical conformance seed
    ///     is `0xCAFEBABEDEADBEEF`.
    /// - Returns: estimated stability in `[0.0, 1.0]`.
    public static func estimate(
        concept: FormalConcept,
        context: FormalContext,
        budget: Int,
        seed: UInt64
    ) -> Double {
        guard budget > 0, !concept.extent.isEmpty else { return 0.0 }

        // XOR with the concept's FNV hash gives each concept a unique
        // deterministic SplitMix64 stream.
        let perConceptSeed = seed ^ FNV.hash64(canonicalKey(concept))
        var rng = SplitMix64(seed: perConceptSeed)
        var hits = 0

        for _ in 0..<budget {
            // Bernoulli(p=0.5): include each extent row when bit 0 of
            // the next RNG word is 1.
            var subset: [FormalContext.RowID] = []
            for rowID in concept.extent {
                if rng.next() & 1 == 1 { subset.append(rowID) }
            }
            // intent(∅) = all attributes (FCA convention). For a
            // non-top concept this almost always misses, which is
            // the correct Bernoulli outcome.
            if context.intent(of: subset) == concept.intent { hits += 1 }
        }

        return Double(hits) / Double(budget)
    }

    /// Canonical string key for per-concept seed mixing.
    ///
    /// Format: extent row indices (comma-separated decimal) + "|" +
    /// intent attributes as "namespace:key:value" ("|"-joined). Both
    /// sides are already sorted at the `FormalConcept` boundary, so
    /// this key is deterministic.
    private static func canonicalKey(_ concept: FormalConcept) -> String {
        let extentPart = concept.extent.map { String($0) }.joined(separator: ",")
        let intentPart = concept.intent
            .map { "\($0.namespace):\($0.key):\($0.value)" }
            .joined(separator: "|")
        return "\(extentPart)|\(intentPart)"
    }
}
