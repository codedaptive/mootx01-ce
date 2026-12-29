// GeniusLocusKit+registerMatrixTier.swift
//
// Registering an estate's `MatrixTier` snapshot.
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

public extension GeniusLocusKit {

    /// Register a `MatrixTier` snapshot for the given estate handle.
    ///
    /// The RecallDirector reads this registry to compute `fieldFit`,
    /// `coOccurrence`, and `temporal` score columns during the `unionBest`
    /// scoring pass. Offline callers can build a tier via `MatrixTier.rebuild(from:)`.
    /// Product refreshes use `requestMatrixRefresh`, whose worker loads records,
    /// folds counts forward, and publishes the completed generation here.
    ///
    /// When no tier is registered for an estate, all matrix score columns
    /// remain 0.0 — correct behaviour for a fresh estate with no captured
    /// content, and safe for estates where matrix scoring has not been
    /// configured.
    ///
    /// - Parameters:
    ///   - tier:   The in-memory `MatrixTier` snapshot to use for recall scoring.
    ///   - handle: The estate this tier is associated with. Must be open.
    func registerMatrixTier(_ tier: MatrixTier, for handle: EstateHandle) {
        // A recall's cached fetch never outlives this change.
        bumpRecallGeneration(handle)
        matrixTiers[handle] = tier
    }
}
