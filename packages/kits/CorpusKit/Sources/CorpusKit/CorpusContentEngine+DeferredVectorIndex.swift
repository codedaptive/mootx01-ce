// CorpusContentEngine+DeferredVectorIndex.swift
// The deferred vector-index bracket for drain bursts, and the default signal.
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
    /// Enter deferred-index mode on the vector store for a drain burst (one
    /// resident-index rebuild per burst — O(N), not O(N²)). Internal seam for
    /// the queue drain files (`CorpusContentEngine+Queue*.swift`).
    func beginDeferredVectorIndex() async throws {
        try await vectorStore.beginDeferredIndex()
    }

    /// Publish the deferred resident vector index at burst end. Internal seam
    /// for the queue drain files (`CorpusContentEngine+Queue*.swift`).
    func publishVectorIndex() async throws {
        try await vectorStore.publishResidentIndex()
    }

    /// The default signal's model ID (for callers driving the vector lane
    /// directly).
    public var modelID: String { slots[0].provider.modelID }

    /// Embed on the default signal (the recall probe surface).
    public func embed(_ text: String) async throws -> Engram {
        try await slots[0].provider.embed(text)
    }
}
