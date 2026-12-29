// GeniusLocusKit+registerGraphCache.swift
//
// Registering an estate's `GraphCache`.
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

    /// Register a `GraphCache` for the given estate handle.
    ///
    /// The RecallDirector reads this cache to populate the `graph` score
    /// column during the `unionBest` scoring pass. The cache must hold
    /// pre-built per-drawer graph centrality scores from the dreaming
    /// cycle; the director performs candidate-frontier lookups only and
    /// never triggers synchronous estate-wide graph traversal (spec §15).
    ///
    /// Re-registering replaces the existing entry. The graph column
    /// remains 0.0 when no cache is registered for an estate — this is
    /// correct, not an error.
    ///
    /// - Parameters:
    ///   - cache:  The pre-built graph centrality cache.
    ///   - handle: The estate this cache is associated with.
    func registerGraphCache(_ cache: some GraphCache, for handle: EstateHandle) {
        // A recall's cached fetch never outlives this change.
        bumpRecallGeneration(handle)
        graphCaches[handle] = cache
    }
}
