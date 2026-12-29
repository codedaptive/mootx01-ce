// CorpusContentEngine+CommitDirectIndex.swift
// Commits one direct index under counts admission.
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
    // MARK: - Maintained counts

    /// Direct-path last-write publication under the same durable-reference
    /// authority as the queue batch. Reference mutation, nondecreasing anchors,
    /// and the corresponding content checkpoint commit together.
    func commitDirectIndex(
        record: CorpusContentRecord, checkpoint: CorpusIndexState, now: Date
    ) async throws {
        await acquireCountsAdmission()
        defer { releaseCountsAdmission() }
        if countsReloadRequired {
            try await reloadCountsFromStorage()
            countsReloadRequired = false
        }
        var references: [(
            reference: PersistedCountsReference, slotIndex: Int,
            countsDocument: Bool, termDigests: Set<String>
        )] = []
        var consumedSubsumedReferences: [(modelID: String, modelVersion: String, contentID: String)] = []
        for index in slots.indices where slots[index].countsAccumulator != nil {
            let modelID = slots[index].provider.modelID
            let modelVersion = slots[index].provider.modelVersion
            let countsDocument: Bool
            var termDigests: Set<String> = []
            if let existing = try await countsStore.referenceFor(
                modelID: modelID, modelVersion: modelVersion, contentID: record.id)
            {
                if existing.digest == record.digest {
                    if existing.isSubsumed {
                        consumedSubsumedReferences.append(
                            (modelID, modelVersion, record.id))
                    }
                    continue
                }
                countsDocument = false
                termDigests.formUnion(existing.growthTermDigests)
            } else {
                countsDocument = try await indexState.state(for: record.id) == nil
            }
            if let accumulator = slots[index].countsAccumulator {
                for term in defaultKeywordTokens(record.text)
                    where !accumulator.countsContainsTerm(term)
                {
                    termDigests.insert(CorpusContentDigest.digest(Data(term.utf8)))
                }
            }
            references.append((
                PersistedCountsReference(
                    modelID: modelID, modelVersion: modelVersion,
                    contentID: record.id, revision: record.revision,
                    digest: record.digest, updatedAt: now,
                    growthTermDigests: Array(termDigests)),
                index, countsDocument, termDigests))
        }
        var anchorRows: [(modelID: String, modelVersion: String, docs: Int, vocab: Int)] = []
        for item in references {
            slots[item.slotIndex].growthTermDigests.formUnion(item.termDigests)
            if item.countsDocument {
                slots[item.slotIndex].countsDocumentCount += 1
            }
            let publishedVocabulary =
                slots[item.slotIndex].countsAccumulator?.countsVocabularySize ?? 0
            slots[item.slotIndex].countsVocabAnchor = max(
                slots[item.slotIndex].countsVocabAnchor,
                publishedVocabulary + slots[item.slotIndex].growthTermDigests.count)
            anchorRows.append((
                item.reference.modelID, item.reference.modelVersion,
                slots[item.slotIndex].countsDocumentCount,
                slots[item.slotIndex].countsVocabAnchor))
        }
        let pendingReferences = references.map(\.reference)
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
                try await indexState.advance(checkpoint, into: txn.rowStore)
            }
        } catch {
            countsReloadRequired = true
            do {
                try await reloadCountsFromStorage()
                countsReloadRequired = false
            } catch let reloadError {
                throw CorpusKitError.storeUnavailable(
                    "direct counts/checkpoint transaction failed: \(error); "
                    + "durable counts reload failed: \(reloadError)")
            }
            throw error
        }
    }
}
