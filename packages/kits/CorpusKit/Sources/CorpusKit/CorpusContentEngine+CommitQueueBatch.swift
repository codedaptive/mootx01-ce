// CorpusContentEngine+CommitQueueBatch.swift
// One function of 150 lines (153 with its doc comment); with the module imports the file passes 150 lines.
// It stays whole under the small-files conversion's no-logic-change rule.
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
    /// Last-write transaction for a durable queue batch. A crash can observe
    /// either the old counts/checkpoints (and replay the durable references) or
    /// the new pair, never a checkpoint that outruns its maintained counts.
    func commitQueueBatch(
        checkpoints: [CorpusIndexState],
        countsUpdates: [(
            contentID: String, revision: Int64, digest: String, text: String
        )],
        now: Date
    ) async throws {
        await acquireCountsAdmission()
        defer { releaseCountsAdmission() }
        // A prior failed commit whose reload ALSO failed leaves the in-memory
        // accumulator dirty; heal from storage before any new fold.
        if countsReloadRequired {
            try await reloadCountsFromStorage()
            countsReloadRequired = false
        }
        var references: [PersistedCountsReference] = []
        var consumedSubsumedReferences: [(modelID: String, modelVersion: String, contentID: String)] = []
        // countsDocument false = revision of an already-admitted identity.
        // The published provider counts stay frozen. Only the identity's
        // compact set of genuinely novel term hashes advances, so obsolete
        // revisions cannot accumulate differently before and after reopen.
        var growthUpdates: [(
            slotIndex: Int, termDigests: Set<String>, countsDocument: Bool
        )] = []
        if !countsUpdates.isEmpty {
            // Deduplicate content IDs once before the slot loop so the batch
            // query (one per slot) fetches exactly the set we need.
            var seenIDs = Set<String>()
            let uniqueContentIDs = countsUpdates.compactMap { update -> String? in
                seenIDs.insert(update.contentID).inserted ? update.contentID : nil
            }
            for index in slots.indices {
                guard slots[index].countsAccumulator != nil else { continue }
                let modelID = slots[index].provider.modelID
                let modelVersion = slots[index].provider.modelVersion
                // Batch-fetch all references for this slot in one WHERE…IN query
                // instead of N individual referenceFor calls. Absent references are
                // nil in the dictionary.
                let existingRefs = try await countsStore.referencesFor(
                    modelID: modelID, modelVersion: modelVersion,
                    contentIDs: uniqueContentIDs)
                var admittedIDs: Set<String> = []
                for update in countsUpdates {
                    guard admittedIDs.insert(update.contentID).inserted else { continue }
                    let countsDocument: Bool
                    var termDigests: Set<String> = []
                    if let existing = existingRefs[update.contentID] {
                        if existing.digest == update.digest {
                            if existing.isSubsumed {
                                consumedSubsumedReferences.append(
                                    (modelID, modelVersion, update.contentID))
                            }
                            continue
                        }
                        countsDocument = false
                        termDigests.formUnion(existing.growthTermDigests)
                    } else {
                        // A prior checkpoint proves this canonical identity
                        // was already represented by the published base.
                        // Revisions add vocabulary but never another document.
                        countsDocument = try await indexState.state(
                            for: update.contentID) == nil
                    }
                    if let accumulator = slots[index].countsAccumulator {
                        for term in defaultKeywordTokens(update.text)
                            where !accumulator.countsContainsTerm(term)
                        {
                            termDigests.insert(CorpusContentDigest.digest(Data(term.utf8)))
                        }
                    }
                    references.append(PersistedCountsReference(
                        modelID: modelID,
                        modelVersion: modelVersion,
                        contentID: update.contentID,
                        revision: update.revision,
                        digest: update.digest,
                        updatedAt: now,
                        growthTermDigests: Array(termDigests)))
                    growthUpdates.append((index, termDigests, countsDocument))
                }
            }
        }

        // Advance the compact growth sets BEFORE the durable commit: anchors
        // written in the transaction reflect the exact same identity-scoped
        // contributions a reopened process loads from the reference rows.
        var touchedSlots: Set<Int> = []
        for update in growthUpdates {
            slots[update.slotIndex].growthTermDigests.formUnion(update.termDigests)
            if update.countsDocument {
                slots[update.slotIndex].countsDocumentCount += 1
            }
            let publishedVocabulary =
                slots[update.slotIndex].countsAccumulator?.countsVocabularySize ?? 0
            slots[update.slotIndex].countsVocabAnchor = max(
                slots[update.slotIndex].countsVocabAnchor,
                publishedVocabulary + slots[update.slotIndex].growthTermDigests.count)
            touchedSlots.insert(update.slotIndex)
        }
        var anchorRows: [(modelID: String, modelVersion: String, docs: Int, vocab: Int)] = []
        for index in touchedSlots.sorted() {
            anchorRows.append((
                slots[index].provider.modelID,
                slots[index].provider.modelVersion,
                slots[index].countsDocumentCount,
                slots[index].countsVocabAnchor))
        }

        let pendingReferences = references
        let pendingSubsumedDeletes = consumedSubsumedReferences
        let pendingAnchors = anchorRows
        let countsStore = self.countsStore
        let indexState = self.indexState
        do {
            try await storage.transaction(isolation: .serializable) { txn in
                for row in pendingSubsumedDeletes {
                    try await countsStore.deleteReference(
                        modelID: row.modelID, modelVersion: row.modelVersion,
                        contentID: row.contentID, into: txn.rowStore)
                }
                for row in pendingReferences {
                    try await countsStore.upsertReference(row, into: txn.rowStore)
                }
                for anchors in pendingAnchors {
                    _ = try await countsStore.updateAnchors(
                        modelID: anchors.modelID, modelVersion: anchors.modelVersion,
                        documentCount: anchors.docs, vocabSize: anchors.vocab,
                        into: txn.rowStore)
                }
                for checkpoint in checkpoints {
                    try await indexState.advance(checkpoint, into: txn.rowStore)
                }
            }
        } catch {
            // Treat the storage transaction as authoritative even when the
            // backend reports an ambiguous commit failure. Rehydrate before
            // another durable reference can be attempted so replay cannot
            // double-fold the in-memory counts.
            countsReloadRequired = true
            do {
                try await reloadCountsFromStorage()
                countsReloadRequired = false
            } catch let reloadError {
                throw CorpusKitError.storeUnavailable(
                    "queue counts/checkpoint transaction failed: \(error); "
                    + "durable counts reload failed: \(reloadError)")
            }
            throw error
        }
    }
}
