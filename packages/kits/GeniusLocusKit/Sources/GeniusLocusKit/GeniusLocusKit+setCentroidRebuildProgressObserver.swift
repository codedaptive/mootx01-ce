// GeniusLocusKit+setCentroidRebuildProgressObserver.swift
//
// The host's container-centroid rebuild observer.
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

    /// Register (or clear, with nil) the host's container-centroid rebuild
    /// observer for `handle`: a full rebuild over a large estate runs for
    /// minutes inside one duty batch, and reports sources folded through this.
    /// The drain command and the resident daemon register a stderr heartbeat;
    /// the kit itself never prints.
    public func setCentroidRebuildProgressObserver(_ handle: EstateHandle, _ observer: CentroidRebuildProgressObserver?) {
        centroidRebuildProgressObservers[handle] = observer
    }
}
