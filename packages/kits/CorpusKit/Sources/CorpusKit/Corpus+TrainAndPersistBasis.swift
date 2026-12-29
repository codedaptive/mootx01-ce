// Corpus+TrainAndPersistBasis.swift
//
// Train a fresh provider for one slot and persist its basis (`trainAndPersistBasis`).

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
    /// Train a FRESH provider on the given chunks' texts and persist the
    /// serialized basis FOR THE GIVEN SLOT. Shared by `reindex` and the
    /// first-ingest auto-train.
    ///
    /// Reconstructs a fresh (untrained) provider from the slot's
    /// `freshBasisBlob`, trains it on the chunk texts through the seam, installs
    /// it as the slot's `provider`, and UPSERTs the resulting basis keyed by
    /// (modelID, modelVersion). `trainedChunkCount` is the count the basis was
    /// trained on (the staleness anchor). Training fresh — not in place —
    /// guarantees the additive `trainOnCorpus` starts from scratch, so the basis
    /// is the canonical from-scratch one and reindex is idempotent.
    /// Precondition: `slots[slotIndex].freshBasisBlob != nil` (the caller checks
    /// this).
    func trainAndPersistBasis(slotIndex: Int, chunks: [Chunk], now: Date) async throws {
        guard let freshBlob = slots[slotIndex].freshBasisBlob,
              let fresh = slots[slotIndex].provider as? any TrainableEmbeddingBasis else {
            // Defensive: trainAndPersistBasis is only invoked when this slot's
            // freshBasisBlob is non-nil and its provider is trainable. If neither
            // holds there is nothing to train; return without persisting a basis.
            return
        }
        // Reconstruct a fresh untrained provider from the empty-basis blob, train
        // it from scratch on the corpus, then install it as the slot's provider.
        let trainedProvider = try fresh.reconstructBasis(from: freshBlob)
        guard let trainable = trainedProvider as? any TrainableEmbeddingBasis else {
            // The reconstructed provider must itself be trainable (it is the same
            // concrete type). If not, the seam is broken; surface it rather than
            // silently persisting an untrained basis.
            throw CorpusKitError.notTrainable(
                "reconstructed provider is not trainable — basis seam invariant violated")
        }
        // `trainable` and `trainedProvider` are the SAME reference object;
        // training via the trainable view mutates the provider we install.
        trainable.trainOnCorpus(texts: chunks.map(\.text))
        slots[slotIndex].provider = trainedProvider
        try await basisStore.upsert(PersistedBasis(
            modelID: trainedProvider.modelID,
            modelVersion: trainedProvider.modelVersion,
            basis: trainable.serializeBasis(),
            trainedAt: now,
            trainedChunkCount: chunks.count
        ))
    }
}
