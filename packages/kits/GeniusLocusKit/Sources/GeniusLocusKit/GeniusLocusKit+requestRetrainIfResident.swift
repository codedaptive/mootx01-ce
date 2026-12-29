// GeniusLocusKit+requestRetrainIfResident.swift
//
// An import tail's request for the basis retrain.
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

    @discardableResult
    public func requestRetrainIfResident(_ handle: EstateHandle, now: Date) async -> Bool {
        guard serveTransport(for: handle) == .resident else { return false }
        guard let sent = try? await enqueueRetrainBasis(reason: .censusDebt, in: handle, now: now) else { return false }
        return sent || dutyQueued[handle]?.contains(.retrainBasis) == true
    }
}
