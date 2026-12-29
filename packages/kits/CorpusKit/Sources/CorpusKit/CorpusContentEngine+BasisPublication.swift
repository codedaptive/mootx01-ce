// CorpusContentEngine+BasisPublication.swift
//
// The reindex pass's publication of retrained bases with their shadow
// generation, and the in-memory restore of the serving bases when the pass
// does not publish. The pass serves `reindex` and the young-basis settle
// (`settleYoungBasisIfGrown`).
//
// The pass trains in staged mode: counts and references commit at train
// time, the basis rows do not. They commit here, in the same shadow mutation
// transaction that flips each trainable model's registry from its building
// shadow to serving, so a reader (and a reopened engine) sees the old basis
// with the old vectors or the new basis with the new vectors, never a mix.
//
// Tested in Tests/Integration/CorpusKitIntegrationTests/:
// KilledRetrainBasisTests.swift and, for the busy refusal and its retries,
// BasisPublicationBusyTests.swift. No unit test file: every path needs a
// constructed engine, its stores and a reindex.

import Foundation
import PersistenceKit
import SynapseKit

extension CorpusContentEngine {
    /// One trainable slot's serving basis, as captured before a reindex trains.
    struct ServingBasis {
        let slotIndex: Int
        let provider: any EmbeddingProvider
        let basisDigest: String
    }

    /// The provider and basis digest of every trainable slot.
    func captureServingBases() -> [ServingBasis] {
        slots.indices
            .filter { slots[$0].provider is any TrainableEmbeddingBasis }
            .map { ServingBasis(slotIndex: $0, provider: slots[$0].provider,
                                basisDigest: slots[$0].basisDigest) }
    }

    /// Puts back the captured providers and digests. The counts fields stay as
    /// training left them: the persisted counts are the new ones.
    func restoreServingBases(_ captured: [ServingBasis]) {
        for basis in captured {
            slots[basis.slotIndex].provider = basis.provider
            slots[basis.slotIndex].basisDigest = basis.basisDigest
        }
    }

    /// Attempts at the publish transaction while another store operation on the
    /// same storage holds the shadow admission. The refusal is immediate, so a
    /// short bounded retry rides out an operation that is about to finish.
    static let basisPublicationAttempts = 5

    /// Commits, in one shadow mutation transaction, the registry flip of every
    /// model in `modelIDs` from its building shadow to serving and the staged
    /// basis rows. Refuses (throws, nothing committed) when any model's
    /// registry no longer holds `shadows[model]` as its building shadow. A busy
    /// refusal from the boundary is retried until `basisPublicationAttempts`
    /// attempts in all have been made (the first try and up to 4 retries); when
    /// every attempt is refused busy it throws `CorpusKitError.storeUnavailable`.
    func publishReindexedBases(
        modelIDs: [String], shadows: [String: Int64], staged: [PersistedBasis]
    ) async throws {
        let vectors = vectorStore
        let bases = basisStore
        var attempt = 1
        while true {
            do {
                try await vectors.withShadowMutationTransaction { rows in
                    try await Self.publishBases(
                        modelIDs: modelIDs, shadows: shadows, staged: staged,
                        vectors: vectors, bases: bases, rows: rows)
                }
                return
            } catch let error as SynapseKitError where error.isShadowMutationBusy {
                guard attempt < Self.basisPublicationAttempts else {
                    throw CorpusKitError.storeUnavailable(
                        "reindex publish refused: the shadow mutation boundary stayed busy for \(attempt) attempts")
                }
                try await Task.sleep(nanoseconds: UInt64(attempt) * 5_000_000)
                attempt += 1
            }
        }
    }

    /// The transaction body: reads and writes only through `rows`.
    private static func publishBases(
        modelIDs: [String], shadows: [String: Int64], staged: [PersistedBasis],
        vectors: VectorStore, bases: BasisStore, rows: any RowStore
    ) async throws {
        for modelID in modelIDs {
            let found = try await rows.query(
                table: "vector_generations",
                where: .eq(Column(table: "vector_generations", name: "model_id"), .text(modelID)),
                orderBy: [], limit: 1, offset: nil)
            guard let expected = shadows[modelID],
                  let registry = found.first,
                  registry["shadow_state"] == .text("building"),
                  registry["shadow_generation"] == .int(expected)
            else {
                throw CorpusKitError.storeUnavailable(
                    "reindex publish refused: \(modelID) no longer holds its building shadow")
            }
        }
        try await vectors.publishShadowRegistry(modelIDs: modelIDs, into: rows)
        for row in staged {
            try await bases.upsert(row, into: rows)
        }
    }
}
