// GeniusLocusKit+registerPreferenceStore.swift
//
// Registering an estate's `PreferenceStore`.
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

    /// Register a `PreferenceStore` for the given estate handle.
    ///
    /// The RecallDirector reads this store to populate the `preference`
    /// score column during the `unionBest` scoring pass. The store must
    /// hold pre-trained per-drawer preference weights from the training
    /// daemon; the director performs candidate-frontier lookups only and
    /// never triggers synchronous preference model updates (spec §15).
    ///
    /// Re-registering replaces the existing entry. The preference column
    /// remains 0.0 when no store is registered — correct for a fresh estate.
    ///
    /// - Parameters:
    ///   - store:  The pre-trained preference weight store.
    ///   - handle: The estate this store is associated with.
    func registerPreferenceStore(_ store: some PreferenceStore, for handle: EstateHandle) {
        // A recall's cached fetch never outlives this change.
        bumpRecallGeneration(handle)
        preferenceStores[handle] = store
    }
}
