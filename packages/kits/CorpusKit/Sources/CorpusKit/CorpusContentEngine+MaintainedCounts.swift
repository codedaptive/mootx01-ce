// CorpusContentEngine+MaintainedCounts.swift
// Maintained counts: reload, admission, persistence and the governor anchors.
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
    func reloadCountsFromStorage() async throws {
        for index in slots.indices {
            guard let blob = slots[index].freshBasisBlob,
                  let witness = slots[index].countsAccumulator,
                  let accumulator = try witness.reconstructBasis(from: blob)
                    as? any TrainableEmbeddingBasis
            else { continue }
            let persisted = try await countsStore.load(
                modelID: slots[index].provider.modelID,
                modelVersion: slots[index].provider.modelVersion)
            if let persisted {
                // Prefers term rows, falls back to the legacy blob — the same
                // decision as the open path, kept in the store so the two
                // cannot diverge.
                try await countsStore.restoreCounts(
                    into: accumulator,
                    modelID: slots[index].provider.modelID,
                    modelVersion: slots[index].provider.modelVersion)
                slots[index].countsDocumentCount = persisted.documentCount
            } else {
                slots[index].countsDocumentCount = 0
            }
            var growthTerms: Set<String> = []
            for reference in try await countsStore.references(
                modelID: slots[index].provider.modelID,
                modelVersion: slots[index].provider.modelVersion)
            {
                // Training-snapshot markers are already represented by the
                // persisted base. They exist only to make a delayed admission
                // consume that fact instead of folding the content twice.
                if reference.isSubsumed { continue }
                growthTerms.formUnion(reference.growthTermDigests)
            }
            slots[index].countsAccumulator = accumulator
            slots[index].growthTermDigests = growthTerms
            // The STORED anchors are the authority, committed with the same
            // reference bytes that reconstruct `growthTermDigests`.
            if let persisted {
                slots[index].countsDocumentCount = persisted.documentCount
                slots[index].countsVocabAnchor = persisted.vocabSize
            } else {
                slots[index].countsVocabAnchor =
                    accumulator.countsVocabularySize
            }
        }
    }

    func acquireCountsAdmission() async {
        if !countsAdmissionActive {
            countsAdmissionActive = true
            return
        }
        await withCheckedContinuation { continuation in
            countsAdmissionWaiters.append(continuation)
        }
    }

    func releaseCountsAdmission() {
        guard !countsAdmissionWaiters.isEmpty else {
            countsAdmissionActive = false
            return
        }
        countsAdmissionWaiters.removeFirst().resume()
    }

    private func persistCounts(now: Date) async throws {
        for slot in slots {
            guard let accumulator = slot.countsAccumulator else { continue }
            let countsStore = self.countsStore
            // The persisted counts are the immutable publication snapshot.
            // Identity-scoped growth references remain authoritative until the
            // next provider publication; deleting them here would lose
            // restart-exact term contributions.
            //
            // Routed through persistCounts so this path uses the same layout
            // decision as the training commit. Splitting the choice across
            // paths would leave a provider term-split by one write and
            // blob-written by another, and the read side prefers term rows —
            // so the blob write would silently lose.
            try await countsStore.persistCounts(
                provider: accumulator,
                modelID: slot.provider.modelID,
                modelVersion: slot.provider.modelVersion,
                documentCount: slot.countsDocumentCount,
                vocabSize: slot.countsVocabAnchor,
                updatedAt: now,
                into: storage.rowStore)
        }
    }

    /// Persist the maintained counts snapshot — a BATCH-boundary write, never
    /// once per record. No production code calls it: admission records
    /// pending reference rows and growth anchors, never the counts blob, and
    /// training commits write counts inside their atomic publication
    /// transaction.
    public func persistCountsSnapshot(now: Date) async throws {
        await acquireCountsAdmission()
        defer { releaseCountsAdmission() }
        try await persistCounts(now: now)
    }

    /// The vocab-growth anchor the autonomic governor reads (content-unit
    /// semantics: documents folded are canonical records, not chunks).
    public func maintainedVocabAnchor() -> Int {
        slots.filter { $0.countsAccumulator != nil }
            .map(\.countsVocabAnchor).max() ?? 0
    }

    /// Canonical records represented by the base snapshot plus durable deltas.
    public func maintainedDocumentCount() -> Int {
        slots.filter { $0.countsAccumulator != nil }
            .map(\.countsDocumentCount).max() ?? 0
    }
}
