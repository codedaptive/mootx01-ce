// GeniusLocusKit+registerVectorStore.swift
//
// Registering and reading an estate's `VectorStore`.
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

    /// Register a `VectorStore` for the given estate handle.
    ///
    /// The RecallDirector uses this store for Hamming top-K nearest-neighbour
    /// recall in `corpusOnly` and `hybrid` modes. The store should be keyed by
    /// drawer IDs (matching `Drawer.id`) so hits join back to LocusKit rows
    /// without an intermediate mapping step.
    ///
    /// Re-registering replaces the existing entry.
    ///
    /// - Parameters:
    ///   - store: The `VectorStore` for Hamming nearest-neighbour recall.
    ///   - handle: The estate this store is associated with. Must be open.
    func registerVectorStore(_ store: VectorStore, for handle: EstateHandle) {
        // A recall's cached fetch never outlives this change.
        bumpRecallGeneration(handle)
        vectorStores[handle] = store
    }

    /// The `VectorStore` registered for `handle`, or `nil` when none has been
    /// registered (e.g. semantic recall was not wired for this estate).
    ///
    /// Public read accessor so a consumer that registered the store elsewhere
    /// (the resident daemon wires it in `AriaMCPMain`) can retrieve it to wire
    /// the standing-signal scheduler's `VectorSimilaritySignal` against the same
    /// store. The actor isolates the registry; this is a plain read.
    func registeredVectorStore(for handle: EstateHandle) -> VectorStore? {
        vectorStores[handle]
    }
}
