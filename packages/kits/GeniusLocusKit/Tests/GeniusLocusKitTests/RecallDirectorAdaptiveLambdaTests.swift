// RecallDirectorAdaptiveLambdaTests.swift
// RecallDirectorAdaptiveLambdaTests: suite declaration and profile helpers; the tests are in the RecallDirectorAdaptiveLambdaTests+*.swift files.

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

// MARK: - RecallDirector adaptive lambda + scoring branch tests
//
// Tests:
//  23. lambdaReducedOnHighRedundancyCorpus — adaptive weights.diversity > base on
//      high-redundancy corpus, producing λ < 0.7
//  24. lambdaDefaultOnLowRedundancyCorpus — adaptive weights.diversity ≈ base on
//      low-redundancy corpus, producing λ ≈ 0.7 (no redundancy bonus applied)
//  25. rrfScoringSkipsMatrixStep — .rrf scoring returns hits without applying
//      matrix (co-occurrence / temporal) signals; matrix column stays 0
//  26. matrixAwareScoringAppliesMatrixStep — .matrixAware applies matrix signals;
//      coOccurrence/temporal column is non-zero when a MatrixTier is registered

/// Suite covering adaptive MMR λ derivation and scoring branch selection.
@Suite("RecallDirector RECALL-MMR-TUNE-001 adaptive lambda and scoring branch", .scratchDirectory)
struct RecallDirectorAdaptiveLambdaTests {

    // MARK: - Helpers

    /// Build a `RecallUnionProfile` where `redundancy` exceeds the high-redundancy
    /// threshold (0.5), triggering the diversityW bonus in `RecallWeights.adaptive`.
    func highRedundancyProfile() -> RecallUnionProfile {
        RecallUnionProfile(
            locusSharpness: 0.3,
            bm25Sharpness: 0.2,
            vectorSharpness: 0.2,
            signalAgreement: 0.5,
            // redundancy > 0.5 triggers +0.15 to diversityW in RecallWeights.adaptive.
            redundancy: 0.8,
            matrixCoherence: 0
        )
    }

    /// Build a `RecallUnionProfile` where `redundancy` is below the threshold,
    /// so no diversity bonus is applied and diversityW stays at base 0.1.
    func lowRedundancyProfile() -> RecallUnionProfile {
        RecallUnionProfile(
            locusSharpness: 0.3,
            bm25Sharpness: 0.2,
            vectorSharpness: 0.2,
            signalAgreement: 0.5,
            // redundancy ≤ 0.5: no diversityW bonus.
            redundancy: 0.1,
            matrixCoherence: 0
        )
    }

    /// Build a minimal `RecallQuerySketch` with no text and no bitmap predicates
    /// so neither the structural-filter nor the free-text bonus applies. This
    /// isolates the effect of the redundancy signal on diversityW.
    func plainSketch() -> RecallQuerySketch {
        RecallQuerySketch(
            frame: RecallFrame(filterChain: [], hydrationLevel: .structured,
                               ordering: .byEventTimeDesc),
            bitmapPredicates: [],
            queryText: nil,
            queryTokens: [],
            queryEngram: nil,
            queryFingerprint: nil,
            latticeAnchor: nil
        )
    }

}
