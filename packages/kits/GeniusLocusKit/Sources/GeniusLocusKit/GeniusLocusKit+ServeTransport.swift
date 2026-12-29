// GeniusLocusKit+ServeTransport.swift
//
// The serving transport per estate.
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

    /// The serving transport for `handle`, `.stdio` unless the resident host
    /// declared itself while the estate was open. A handle that is not open
    /// (closed, or never opened on this kit) answers `.stdio`.
    public func serveTransport(for handle: EstateHandle) -> ServeTransport {
        serveTransports[handle] ?? .stdio
    }

    /// Declare the serving transport for `handle`; the resident host sets
    /// `.resident` when it starts. On a handle not in the registry (closed,
    /// never opened on this kit, or mid-close) it stores nothing and returns,
    /// so nothing outlives the estate's `close`.
    public func setServeTransport(_ handle: EstateHandle, _ transport: ServeTransport) {
        guard registry[handle] != nil else { return }
        serveTransports[handle] = transport
    }
}
