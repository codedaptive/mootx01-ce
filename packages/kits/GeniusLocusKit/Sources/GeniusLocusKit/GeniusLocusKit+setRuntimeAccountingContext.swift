// GeniusLocusKit+setRuntimeAccountingContext.swift
//
// The process-wide model admission ledger.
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

    /// The product installs one process-wide admission ledger before opening
    /// estates. Existing encoder and reranker factories retain its leases.
    public func setRuntimeAccountingContext(_ context: RuntimeModelAccountingContext?) {
        runtimeAccountingContext = context
    }
}
