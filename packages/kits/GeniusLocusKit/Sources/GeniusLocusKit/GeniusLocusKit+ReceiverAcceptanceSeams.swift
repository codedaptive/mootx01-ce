// GeniusLocusKit+ReceiverAcceptanceSeams.swift
//
// Debug-build test seams of receiver acceptance.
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

    #if DEBUG
    func setReceiverAcceptanceFault(_ fault: (@Sendable (String) throws -> Void)?) { receiverAcceptanceFault = fault }

    @_spi(Testing) public func receiverAcceptanceDecision(for handle: EstateHandle) -> ReceiverAcceptanceDecision? {
        receiverAcceptanceDecisions[handle]
    }
    #endif
}
