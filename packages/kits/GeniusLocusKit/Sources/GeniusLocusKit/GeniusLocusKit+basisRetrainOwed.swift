// GeniusLocusKit+basisRetrainOwed.swift
//
// Whether an estate's corpus owes a basis retrain.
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

    /// A handle not in the registry (closed, never opened on this kit, or
    /// mid-close) answers false without throwing; it mounts no queue. The
    /// registry is checked before the Corpus because close drops the Corpus
    /// after the registry entry, so mid-close the Corpus would still answer
    /// for an estate that is going. An open estate with no Corpus answers
    /// false too, and the duty census's retrain step reads that as 0; neither
    /// it nor `drainStatuses` reads a stale handle, since both refuse one with
    /// `estateNotOpen` first.
    public func basisRetrainOwed(for handle: EstateHandle) async throws -> Bool {
        guard registry[handle] != nil, let corpus = corpusKits[handle] else { return false }
        if lastReindexCompleted[handle] == false { return true }
        return try await corpus.basisRetrainOwed()
    }
}
