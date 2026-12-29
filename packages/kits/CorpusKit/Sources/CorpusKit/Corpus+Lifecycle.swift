// Corpus+Lifecycle.swift
//
// Lifecycle: `destroyRecallIndex`.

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
    // MARK: - Lifecycle

    /// Destroy the corpus's recall index.
    ///
    /// Clears the durable InvertedIndexStore (SQLite iix_termfreqs + iix_doclens
    /// rows), the chunk-source map, and THIS CORPUS'S vector rows from the
    /// VectorStore (ownership-scoped: its own chunk IDs under its held models —
    /// never rows other lanes wrote to shared storage) so this corpus no longer
    /// participates in recall.
    ///
    /// Chunk rows are not deleted by this call — they remain in the backing
    /// storage. What is destroyed is the corpus's active recall capability:
    /// after this call, `recall` returns empty results and `ingest` would
    /// re-index from scratch. To erase verbatim chunk content, call
    /// `expunge(sourceID:now:)` before `destroyRecallIndex`. Erasure rows
    /// (`corpus_erasures`) are never deleted by this call.
    ///
    /// Called by `GeniusLocusKit.destroy(storage:corpusStorage:handle:)` as part
    /// of the coordinated estate teardown path. The caller must ensure the estate
    /// is closed (not in use) before calling this.
    public func destroyRecallIndex() async throws {
        // 1. Clear the durable InvertedIndexStore and chunk-source map.
        //    deleteAll() removes every iix_termfreqs and iix_doclens row in one
        //    call and wipes the in-memory state — no per-chunk iteration needed.
        try await invertedIndex.deleteAll()
        chunkSourceMap.removeAll()

        // 2. Delete THIS CORPUS'S vector rows from the VectorStore —
        //    OWNERSHIP-SCOPED. The corpus owns
        //    exactly the rows keyed by its own chunk IDs under its held
        //    models' modelIDs; on shared storage the vectors table can also
        //    hold rows written by other lanes (drawer-keyed signals, other
        //    consumers), and destroying the corpus's recall index must never
        //    delete those. The chunk inventory comes from the
        //    chunks table, so it covers every chunk this corpus ever wrote
        //    vectors for (already-removed sources' deletes are no-ops).
        //    Whole-table teardown (`destroyAllVectors`) is reserved for the
        //    whole-estate destruction path in GeniusLocusKit.destroy.
        let heldModelIDs = slots.map { $0.provider.modelID }
        for sourceID in try await bundleStore.allSourceIDs() {
            for chunk in try await bundleStore.chunksForSource(sourceID) {
                for modelID in heldModelIDs {
                    try await vectorStore.deleteAllVectors(
                        itemID: chunk.id.uuidString,
                        modelID: modelID
                    )
                }
            }
        }

        // 3. Wipe the persisted trained basis. A destroyed
        //    corpus must leave no orphaned basis row FOR ANY held modelID: the
        //    next open would otherwise reconstruct a trained provider whose
        //    basis no longer matches any stored vectors. basisStore.deleteAll()
        //    clears every row regardless of modelID, so all held signals' bases
        //    are wiped in one call.
        try await basisStore.deleteAll()
        try await countsStore.deleteAll()
        try await removedSourceStore.deleteAll()
    }
}
