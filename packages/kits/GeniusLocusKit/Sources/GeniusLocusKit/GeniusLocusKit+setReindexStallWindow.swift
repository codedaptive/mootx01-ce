// GeniusLocusKit+setReindexStallWindow.swift
//
// The test seam that shortens `reindexMissing`'s stall wait.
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

    /// Set `reindexStallWindow` (a stored actor property cannot be assigned
    /// from outside the actor); the seam tests use to shorten the wait.
    internal func setReindexStallWindow(_ seconds: TimeInterval) {
        reindexStallWindow = seconds
    }
}
