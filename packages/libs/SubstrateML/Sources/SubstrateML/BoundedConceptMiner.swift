// BoundedConceptMiner.swift
//
// Part of bounded Formal Concept Analysis; the overview is in FormalConceptAnalysis.swift.
//
// `mine(context:)` is in BoundedConceptMiner+Mine.swift.

import Foundation
import SubstrateTypes

// MARK: - Bounded concept miner

/// Bounded concept mining over a materialized `FormalContext`.
///
/// "Bounded" is the contract, not a tuning detail: the miner seeds
/// only from frequent single attributes (support ≥ `minSupport`),
/// takes ONE closure per seed, deduplicates by intent, and truncates
/// to `maxConcepts`. Cost is O(|attributes| × closure) — polynomial,
/// no exponential path.
///
/// When `stabilityBudget > 0`, each emitted concept is additionally
/// passed to `StabilityEstimator.estimate(concept:context:budget:seed:)`
/// and the result is stored in `FormalConcept.stability`. This is the
/// sampled (bounded) approximation — never exact Kuznetsov stability.
///
/// Deterministic by construction: seeds are visited in the context's
/// sorted attribute order, and the result ordering is fully
/// specified (support desc, then intent size asc, then lexicographic
/// intent), so equal inputs yield identical output across runs.
public struct BoundedConceptMiner: Sendable {
    /// Minimum extent size for a seed attribute and for an emitted
    /// concept. Values below 1 are clamped to 1 (an empty-extent
    /// concept is never emitted).
    public let minSupport: Int
    /// Maximum intent size of an emitted concept; closures larger
    /// than this are skipped.
    public let maxIntentSize: Int
    /// Maximum number of concepts returned (post-sort truncation).
    public let maxConcepts: Int
    /// Seed strategy. Default `.single` seeds from single attributes only.
    /// `.multi` additionally seeds
    /// from frequent 2-attribute combinations.
    public let seedMode: SeedMode
    /// Maximum number of 2-attribute seed pairs explored in `.multi`
    /// mode. Caps computational cost for contexts with many frequent
    /// attributes. Ignored in `.single` mode. `Int.max` (default)
    /// means no cap beyond `maxConcepts`.
    public let maxSeeds: Int
    /// Number of Bernoulli(p=0.5) samples for the sampled stability
    /// estimator. Zero (default) skips stability estimation entirely,
    /// leaving `FormalConcept.stability == nil`.
    public let stabilityBudget: Int
    /// Seed for the stability estimator. Mixed with each concept's FNV
    /// hash to give per-concept deterministic RNG streams. The canonical
    /// conformance seed is `0xCAFEBABEDEADBEEF`; this default matches
    /// the conformance vectors so callers that do not override get the
    /// conformance-gated behavior out of the box.
    public let stabilitySeed: UInt64

    public init(
        minSupport: Int,
        maxIntentSize: Int,
        maxConcepts: Int,
        seedMode: SeedMode = .single,
        maxSeeds: Int = Int.max,
        stabilityBudget: Int = 0,
        stabilitySeed: UInt64 = 0xCAFEBABEDEADBEEF
    ) {
        self.minSupport = minSupport
        self.maxIntentSize = maxIntentSize
        self.maxConcepts = maxConcepts
        self.seedMode = seedMode
        self.maxSeeds = maxSeeds
        self.stabilityBudget = stabilityBudget
        self.stabilitySeed = stabilitySeed
    }
}
