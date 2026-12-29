// ServeTransport.swift
//
// How the process serving an estate was started.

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

/// How the process serving an estate was started. A stdio serve is stateless
/// and does only what it is asked: an import encodes and returns, and the
/// caller runs `mootx01 drain` or `moot_reindex` for the basis. The resident
/// daemon owns the estate's upkeep, so an import there queues the retrain
/// for the resident's own duty worker.
public enum ServeTransport: String, Sendable, Equatable {
    case stdio
    case resident
}
