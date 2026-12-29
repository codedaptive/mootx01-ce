// Corpus+Counts.swift
//
// Counts and source lookups: `count`, `indexedSourceIDs` and `sourceIDs(forChunkIDs:)`.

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
    /// Count the total chunks in the bundle store across all sources.
    ///
    /// This count does not decrease when `remove(sourceID:)` is called —
    /// removed chunks are still stored but no longer appear in recall results.
    /// After `expunge(sourceID:)`, rows remain but their text is zeroed.
    public func count() async throws -> Int {
        // Excludes removed (recall-suppressed) sources: a removed source's chunks
        // remain stored but must not be counted as live recall content.
        // Fast path when nothing is removed (a plain row count).
        let removed = try await removedSourceStore.removedIDs()
        if removed.isEmpty { return try await bundleStore.count() }
        let all = try await bundleStore.allChunks()
        return all.filter { !removed.contains($0.sourceID) }.count
    }

    /// Return the set of all distinct source IDs (drawer IDs) currently in the
    /// chunks table — i.e. every drawer that has been ingested into this Corpus.
    ///
    /// Used by `GeniusLocusKit.reindexMissing(handle:)` to identify which
    /// drawers already have at least one chunk and can be skipped during
    /// a backfill sweep. The query touches all chunk rows but is only used
    /// in maintenance/admin contexts, never on hot paths.
    public func indexedSourceIDs() async throws -> Set<String> {
        try await bundleStore.allSourceIDs()
    }

    /// Resolve chunk IDs to the source (drawer) IDs that own them.
    ///
    /// Reads the warm in-memory `chunkSourceMap` (chunk id → source_id) that
    /// `init` loads and every ingest maintains — no table scan, no body
    /// decode. IDs with no mapping (never ingested, or from another estate)
    /// are simply absent from the result.
    ///
    /// Used by `GeniusLocusKit.huntContradictions` to map vector rows —
    /// which the encode pipeline keys by CHUNK UUID — back to the drawers
    /// whose content they embed, so kNN hits on the corpus lane become
    /// drawer-pair candidates.
    public func sourceIDs(forChunkIDs ids: [UUID]) -> [UUID: String] {
        var out: [UUID: String] = [:]
        out.reserveCapacity(ids.count)
        for id in ids {
            if let source = chunkSourceMap[id] { out[id] = source }
        }
        return out
    }
}
