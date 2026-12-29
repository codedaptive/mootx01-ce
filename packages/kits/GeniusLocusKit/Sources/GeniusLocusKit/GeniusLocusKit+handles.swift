// GeniusLocusKit+handles.swift
//
// The open estates: their count and their handles.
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

    /// Number of estates currently open. Useful in tests and in
    /// diagnostics; the canonical listing surface is `handles`.
    public var openEstateCount: Int { registry.count }

    /// Snapshot of currently-open estate handles.
    ///
    /// Returns a fresh array on each call; the registry is not
    /// observable directly. Callers that need a stable ordering across
    /// reads should sort the result themselves.
    public var handles: [EstateHandle] {
        Array(registry.keys)
    }
}
