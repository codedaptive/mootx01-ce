// GeniusLocusKit+storageBackend.swift
//
// The persistence backend an open estate is on.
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

    /// The persistence backend the estate at `handle` was opened on, or nil
    /// when the handle is not open. Status surfaces (the resident's
    /// `/api/admin/estates`) report this instead of guessing from the
    /// process environment, so a server hosting several estates on
    /// different backends labels each one correctly.
    public func storageBackend(for handle: EstateHandle) -> EstateStorageBackend? {
        guard registry[handle] != nil, let storage = storages[handle] else { return nil }
        switch storage.configuration.backend {
        case .sqlite: return .sqlite
        case .postgresql: return .postgresql
        case .inMemory: return .inMemory
        }
    }
}
