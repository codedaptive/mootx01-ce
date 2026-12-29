// CorpusContentEngine+EngineMode.swift
// The engine's mode, index unit and the resources it lends to the scoped LSA service.
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import SynapseKit
import Synchronization

extension CorpusContentEngine {
    /// Resources for the scoped LSA service. The service reuses this engine's
    /// source and generation-aware stores; it never creates a parallel corpus.
    public func scopedLSAResources() -> (storage: any Storage, vectorStore: VectorStore, source: any CorpusContentSource) {
        (storage, vectorStore, source)
    }

    /// The operating mode and index unit this engine was opened with.
    public nonisolated var engineMode: CorpusContentEngineMode { CorpusContentEngineMode(mode: configuration.mode, indexUnit: configuration.indexUnit) }
    /// Whether every indexed unit is a whole content record keyed by its
    /// content id (`.wholeContent`), so a content id names its stored row.
    /// The scoped dense reads (`within:`) read rows by content id only then.
    package var indexesWholeContent: Bool { configuration.indexUnit == .wholeContent }
}
