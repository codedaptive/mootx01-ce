// RecallDirectorAdaptiveLambdaTests+LambdaAdaptation.swift
// RecallDirectorAdaptiveLambdaTests: adaptive lambda on high- and low-redundancy profiles (suite declared in RecallDirectorAdaptiveLambdaTests.swift).

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import SubstrateTypes
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension RecallDirectorAdaptiveLambdaTests {
    // MARK: - 23. lambdaReducedOnHighRedundancyCorpus

    /// When the corpus has high redundancy (profile.redundancy > 0.5), adaptive
    /// weights apply a +0.15 diversity bonus. After normalisation, weights.diversity
    /// exceeds the base fraction (0.1 / total_base), so the adaptive λ formula
    /// λ = clamp(0.7 − (diversity − 0.1) × 0.5, 0.5, 0.9) yields λ < 0.7.
    ///
    /// This test calls `RecallWeights.adaptive` directly, computes the expected λ
    /// from the returned weights, and asserts it is strictly below 0.7.
    @Test
    func lambdaReducedOnHighRedundancyCorpus() {
        let sketch  = plainSketch()
        let profile = highRedundancyProfile()

        let weights = RecallWeights.adaptive(for: sketch, profile: profile)

        // With high redundancy: diversityW = 0.1 + 0.15 = 0.25 before normalisation.
        // Base total (plain sketch, no bonuses): 0.2+0.2+0.2+0.1+0.1+0.25+0.1 = 1.15.
        // Normalised diversity = 0.25 / 1.15 ≈ 0.2174.
        // λ = clamp(0.7 − (0.2174 − 0.1) × 0.5, 0.5, 0.9) = clamp(0.7 − 0.0587, …) ≈ 0.641.
        // So λ must be < 0.7.
        let lambda = min(Float(0.9), max(Float(0.5), 0.7 - (weights.diversity - 0.1) * 0.5))
        #expect(lambda < 0.7,
                "high-redundancy corpus must produce λ < 0.7, got \(lambda) (diversity=\(weights.diversity))")
        // Confirm the diversity weight itself is raised above base (0.1 / 1.0 = 0.1).
        #expect(weights.diversity > 0.1,
                "high-redundancy profile must raise diversity weight above base 0.1, got \(weights.diversity)")
    }

    // MARK: - 24. lambdaDefaultOnLowRedundancyCorpus

    /// When the corpus has low redundancy (profile.redundancy ≤ 0.5), no diversity
    /// bonus is applied. With a plain sketch (no text, no bitmap predicates), the
    /// total base is 0.2+0.2+0.2+0.1+0.1+0.1+0.1 = 1.0, so diversityW normalises
    /// to exactly 0.1. The λ formula then yields 0.7 − (0.1 − 0.1) × 0.5 = 0.7.
    @Test
    func lambdaDefaultOnLowRedundancyCorpus() {
        let sketch  = plainSketch()
        let profile = lowRedundancyProfile()

        let weights = RecallWeights.adaptive(for: sketch, profile: profile)

        // With low redundancy and a plain sketch, diversityW = 0.1, total = 1.0.
        // Normalised diversity = 0.1. λ = 0.7 − (0.1 − 0.1) × 0.5 = 0.7.
        let lambda = min(Float(0.9), max(Float(0.5), 0.7 - (weights.diversity - 0.1) * 0.5))
        #expect(abs(lambda - 0.7) < 1e-5,
                "low-redundancy corpus must produce λ ≈ 0.7, got \(lambda) (diversity=\(weights.diversity))")
    }
}
