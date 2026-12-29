// EstateStorageBackend.swift
//
// The PersistenceKit backend an estate is open on, as status surfaces name it.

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

/// The three PersistenceKit backends an estate can be open on, named as the
/// status surfaces print them. The raw values are the labels moot-mgr's
/// estate table binds to; changing one changes what operators see.
public enum EstateStorageBackend: String, Sendable, Equatable {
    case sqlite = "SQLite"
    case postgresql = "PostgreSQL"
    case inMemory = "InMemory"
}
