// Corpus+MaintainedCounts.swift
//
// Maintained counts (incremental counts): fold chunks into the trainable
// slots' accumulators, persist them at batch boundaries, and the active-chunk read.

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
    // MARK: - Maintained counts (incremental counts)

    /// Fold the written chunks into every trainable slot's maintained-counts
    /// accumulator — the per-chunk "increment as we go" write path
    /// (`addToCounts`). Cheap (O(chunk·vocab)); non-trainable slots are skipped.
    /// Does NOT persist: persistence batches at the caller's boundary
    /// (`persistMaintainedCounts`), because re-serializing the whole counts blob
    /// per chunk would be O(N·vocab) over an import.
    func foldChunksIntoCounts(_ chunks: [Chunk]) {
        guard !chunks.isEmpty else { return }
        for index in slots.indices where slots[index].countsAccumulator != nil {
            for chunk in chunks {
                slots[index].countsAccumulator!.addToCounts(text: chunk.text)
            }
            slots[index].countsDocumentCount += chunks.count
        }
    }

    /// All chunks EXCLUDING those of removed (recall-suppressed) sources.
    ///
    /// The retrain and rebuild paths — `ingest` and `ingestBatch` (the basis
    /// retrain check and the first-basis train) and reindex — read this instead of
    /// `bundleStore.allChunks()` so a source cleared by `remove(sourceID:)` cannot
    /// resurface. Re-ingesting a source clears its removed-row so it returns to the
    /// active set. Each call reads the removed-source ids and every chunk row from
    /// the store, then filters in memory.
    func activeChunks() async throws -> [Chunk] {
        let removed = try await removedSourceStore.removedIDs()
        let allowed = try await bundleStore.allowedRankingIDs()
        return try await bundleStore.allChunks().filter { allowed.contains($0.id) && !removed.contains($0.sourceID) }
    }

    /// The maximum maintained vocabulary size across all trainable slots — the
    /// cheap anchor the autonomic governor's vocab-growth retrain trigger reads
    /// Returns 0 when no trainable slot is present, so the trigger
    /// never fires for a non-trainable corpus (correct: nothing to retrain).
    ///
    /// Reads the in-memory accumulators (current as of the last folded chunk),
    /// not the store — the governor runs in-process with the resident corpus, so
    /// this is a cheap field read, not a query.
    public func maintainedVocabAnchor() -> Int {
        slots.compactMap { $0.countsAccumulator?.countsVocabularySize }.max() ?? 0
    }

    /// Persist every trainable slot's maintained counts + growth anchors to the
    /// counts table. Called at BATCH boundaries (end of ingest / ingestBatch /
    /// reindex), never per chunk. Keyed by the slot's serving (modelID,
    /// modelVersion) — the accumulator shares that key. `now` is the caller's
    /// instant (determinism).
    func persistMaintainedCounts(now: Date) async throws {
        for slot in slots {
            guard let accumulator = slot.countsAccumulator else { continue }
            // Same layout decision as the other two write paths — see
            // CorpusProviderCountsStore.persistCounts. This is the path whose
            // cost the batching exists to amortize: re-serializing the whole
            // counts blob per chunk is O(N·vocab) over an import, which term
            // rows remove.
            try await countsStore.persistCounts(
                provider: accumulator,
                modelID: slot.provider.modelID,
                modelVersion: slot.provider.modelVersion,
                documentCount: slot.countsDocumentCount,
                vocabSize: accumulator.countsVocabularySize,
                updatedAt: now,
                into: storage.rowStore)
        }
    }
}
