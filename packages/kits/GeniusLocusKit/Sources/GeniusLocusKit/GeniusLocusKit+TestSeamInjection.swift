// GeniusLocusKit+TestSeamInjection.swift
//
// Test-only injection of the recall degradation seams.
// Part of the GeniusLocusKit actor; its stored state is in GeniusLocusKit.swift.

import ConvergenceKit
import CorpusKit
import CorpusKitProviders
import FactExtractionKit
import LatticeLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateML
import SubstrateTypes
import SynapseKit

extension GeniusLocusKit {

    /// Inject a Hamming vector lane error for the next recall call.
    ///
    /// Intended for tests only (`@testable import`). Sets the single-use
    /// `_testForceVectorHammingError` seam. Never call in production code.
    func _inject(vectorHammingError error: Error) {
        _testForceVectorHammingError = error
    }

    /// Inject an embed error for the next `compileSketch` call.
    ///
    /// Intended for tests only. Never call in production code.
    func _inject(embedError error: Error) {
        _testForceEmbedError = error
    }

    /// Inject a pool `getDrawers` error for the next `recallUnionBest` step 5.5 call.
    ///
    /// Intended for tests only. Never call in production code.
    func _inject(poolGetDrawersError error: Error) {
        _testForcePoolGetDrawersError = error
    }

    /// Inject an MMR body-hydration error for the next `recallUnionBest` step 9.5 call.
    ///
    /// Intended for tests only. Never call in production code.
    func _inject(mmrHydrationError error: Error) {
        _testForceMMRHydrationError = error
    }

    /// Inject a return-hits body-hydration error for the next `recallUnionBest` step 10.5 call.
    ///
    /// Intended for tests only. Never call in production code.
    func _inject(returnHydrationError error: Error) {
        _testForceReturnHydrationError = error
    }

    /// Inject a hybrid `getDrawers` error for the next `recallHybrid` frontier load call.
    ///
    /// Intended for tests only. Never call in production code.
    func _inject(hybridGetDrawersError error: Error) {
        _testForceHybridGetDrawersError = error
    }

    /// Inject a corpusOnly `getDrawers` error for the next `hydrateHits` call.
    ///
    /// Intended for tests only. Never call in production code.
    func _inject(corpusOnlyGetDrawersError error: Error) {
        _testForceCorpusOnlyGetDrawersError = error
    }
}
