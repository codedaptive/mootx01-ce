// Corpus+VectorIndex.swift
//
// The deferred vector index seams the ingest drain calls around a burst.

import ConvergenceKit
import ConvergenceKitFederation
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import Synchronization
import QueueKit
import SubstrateLib
import SubstrateML
import SubstrateTypes
import SynapseKit

extension Corpus {
    /// Enter deferred-index mode on the vector store for a drain burst.
    ///
    /// The ingest drain (CorpusIngestQueue) calls this before ingesting a drained
    /// batch so the burst's resident-index rebuilds collapse into a single rebuild
    /// at `publishVectorIndex()` — O(N) bulk import instead of O(N²). Internal
    /// seam for the ingest-queue extension.
    func beginDeferredVectorIndex() async throws {
        try await vectorStore.beginDeferredIndex()
    }

    /// Publish the deferred resident vector index (one rebuild) at the end of a
    /// drain burst / drain barrier. No-op when nothing was deferred. Internal seam
    /// for the ingest-queue extension.
    func publishVectorIndex() async throws {
        try await vectorStore.publishResidentIndex()
    }
}
