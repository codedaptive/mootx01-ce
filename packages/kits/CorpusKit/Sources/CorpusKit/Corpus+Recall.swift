// Corpus+Recall.swift
//
// Recall and soft removal: `recall`, `remove(sourceID:)` and `removeFromRecall`.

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
    /// Recall the top-k chunks relevant to a query.
    ///
    /// Embeds the query, then fuses vector kNN hits and BM25 keyword
    /// hits via Reciprocal Rank Fusion (SPEC § 5, B-4). Both passes are
    /// filtered to the model id the Corpus was configured with.
    ///
    /// - Parameters:
    ///   - query: Natural language query text.
    ///   - limit: Maximum number of results. Defaults to 10.
    ///   - now: Wall-clock time (reserved; included for API symmetry
    ///     with ingest and determinism discipline).
    /// - Returns: Scored chunks ranked by fused relevance, descending.
    public func recall(_ query: String, limit: Int = 10, now: Date) async throws -> [ScoredChunk] {
        // Single-signal entry point: recall runs on the DEFAULT signal (the
        // first held provider). Per-signal fan-out is exposed additively via
        // `floatNearestPerSignal` ; this method is unchanged
        // for existing callers.
        let provider = defaultProvider
        let probe = try await provider.embed(query)
        return try await HybridRecall.recall(
            probe: probe,
            query: query,
            modelID: provider.modelID,
            limit: limit,
            vectorStore: vectorStore,
            invertedIndex: invertedIndex,
            bundleStore: bundleStore
        )
    }

    /// Remove a source document from the recall index.
    ///
    /// Removes the source's chunks from BM25 and deletes their vectors
    /// from VectorStore. Chunk rows are not deleted from content storage;
    /// the source will no longer appear in recall results after this call.
    /// To additionally erase the verbatim chunk text, use
    /// `expunge(sourceID:now:)` instead.
    ///
    /// - Parameter sourceID: The source document identifier supplied to
    ///   `ingest`.
    public func remove(sourceID: String) async throws {
        // `removed_at` is audit-only metadata (presence is what the active-chunk
        // filter reads), so this legacy remove path uses `Date()` directly;
        // it is not a deterministic computation input.
        try await removeFromRecall(sourceID: sourceID, removedAt: Date())
    }

    /// The soft-removal path: BM25 rows, the chunk-source map entries and
    /// every held model's vector rows for the source's chunks are deleted, and
    /// the source is recorded in `removed_sources` with `removedAt`.
    private func removeFromRecall(sourceID: String, removedAt: Date) async throws {
        let chunks = try await bundleStore.chunksForSource(sourceID)
        // Vector deletion fans out across every held provider's modelID so no
        // slot leaves orphan rows for a removed source. For N=1 this inner loop
        // runs once. The modelIDs are gathered once up front (stable for the
        // corpus lifetime) so the per-chunk loop does not re-read `slots`.
        let modelIDs = slots.map { $0.provider.modelID }
        for chunk in chunks {
            try await invertedIndex.remove(itemID: chunk.id.uuidString)
            chunkSourceMap.removeValue(forKey: chunk.id)
            // Delete ALL vector_index rows for this chunk under EVERY held
            // modelID, not just the binary engram at vector_index=0: the float
            // lane stores a second row at vector_index=1 under the same
            // item_id. deleteAllVectors removes both and invalidates the float
            // index so a removed source cannot resurface through any signal's
            // dense float lane.
            for modelID in modelIDs {
                try await vectorStore.deleteAllVectors(
                    itemID: chunk.id.uuidString,
                    modelID: modelID
                )
            }
        }
        // Record the source as removed so a subsequent reindex / first-ingest
        // train (including the auto-triggered governor reindex) does NOT re-embed
        // it back into recall from the chunks table. (Keyword recall is already
        // suppressed above by removing the source's rows from the durable
        // InvertedIndexStore.)
        try await removedSourceStore.markRemoved(sourceID, now: removedAt)
    }
}
