// CorpusContentEngine+PrepareProviderTraining.swift
// Computes one provider's training generation off the actor.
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
    static func prepareProviderTraining(
        job: ProviderTrainingJob,
        allIDs: [CorpusContentID],
        indexedStates: [CorpusContentID: CorpusIndexState],
        source: any CorpusContentSource,
        now: Date,
        budget: RetrainingBudget?
    ) async throws -> (PreparedProviderTraining, RetrainingOutcome) {
        let provider = try job.witness.reconstructBasis(from: job.freshBasisBlob)
        guard let trainable = provider as? any TrainableEmbeddingBasis else {
            throw CorpusKitError.notTrainable(
                "reconstructed provider is not trainable — basis seam invariant violated")
        }
        guard let countsAccumulator =
            try job.witness.reconstructBasis(from: job.freshBasisBlob)
                as? any TrainableEmbeddingBasis
        else {
            throw CorpusKitError.notTrainable(
                "reconstructed counts provider is not trainable — basis seam invariant violated")
        }

        var subsumedPendingReferences: [PersistedCountsReference] = []
        // IDs listed in activeContentIDs() but resolved nil from the
        // source during corpus preparation. Each becomes a non-subsumed sentinel
        // reference row, upserted inside the publication transaction after
        // deleteReferences, so trainedChunkCount + |pending| == |allIDs| stays
        // population-consistent by construction. The actor logs them at warning
        // level after the transaction commits.
        var skippedIDs: [CorpusContentID] = []
        var documentCount = 0
        var allTexts: [String] = []
        if budget != nil { allTexts.reserveCapacity(allIDs.count) }
        var cursor = 0
        while cursor < allIDs.count {
            let end = min(cursor + Self.trainingPageSize, allIDs.count)
            var texts: [String] = []
            texts.reserveCapacity(end - cursor)
            for id in allIDs[cursor..<end] {
                if let record = try await source.record(for: id) {
                    // Train the basis on the same text the dense lane uses at
                    // embed time — effectiveDenseText (denseCompositionText when
                    // set, verbatim text otherwise). This keeps the basis
                    // vocabulary coherent with the composed vectors: both the
                    // training corpus and the per-document embed use the same
                    // text surface, so the basis projects the dense text into
                    // a geometry that the query (always lexical/short) can match.
                    // For a record without a dense-composition text,
                    // effectiveDenseText is the verbatim text.
                    texts.append(record.effectiveDenseText)
                    let indexed = indexedStates[record.id]
                    if indexed?.revision != record.revision
                        || indexed?.digest != record.digest
                        || indexed?.indexVersion != Self.indexVersion
                    {
                        subsumedPendingReferences.append(
                            PersistedCountsReference(
                                modelID: job.modelID,
                                modelVersion: job.modelVersion,
                                contentID: record.id,
                                revision: record.revision,
                                digest: record.digest,
                                updatedAt: now,
                                flags: PersistedCountsReference.flagSubsumed))
                    }
                } else {
                    // Source returned nil for a listed ID; it is skipped. A sentinel
                    // reference row is written inside the publication transaction
                    // (non-subsumed, so it counts as a pending delta on the next pass) to keep the
                    // population invariant: trainedChunkCount + |pending| == |allIDs|.
                    skippedIDs.append(id)
                }
            }
            if budget == nil { trainable.accumulateTraining(texts: texts) }
            else { allTexts.append(contentsOf: texts) }
            for text in texts { countsAccumulator.addToCounts(text: text) }
            documentCount += texts.count
            cursor = end
        }
        let outcome: RetrainingOutcome
        if let budget {
            outcome = trainable.trainOnCorpus(texts: allTexts, budget: budget)
        } else {
            trainable.finalizeTraining()
            outcome = .completed
        }

        let basisBlob = trainable.serializeBasis()
        let digest = CorpusContentDigest.digest(basisBlob)
        return (PreparedProviderTraining(
            job: job,
            provider: provider,
            countsAccumulator: countsAccumulator,
            basisRow: PersistedBasis(
                modelID: job.modelID,
                modelVersion: job.modelVersion,
                basis: basisBlob,
                trainedAt: now,
                trainedChunkCount: documentCount),
            countsRow: PersistedCounts(
                modelID: job.modelID,
                modelVersion: job.modelVersion,
                counts: countsAccumulator.serializeCounts(),
                documentCount: documentCount,
                vocabSize: countsAccumulator.countsVocabularySize,
                updatedAt: now),
            basisDigest: digest,
            subsumedReferences: subsumedPendingReferences,
            skippedIDs: skippedIDs), outcome)
    }
}
