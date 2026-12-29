import CorpusKit
import Foundation
import PersistenceKit
import SynapseKit

extension ScopedLSAIndex {
    /// A complete bounded cohort is required before any shadow state is opened.
    /// `stillCurrent` rechecks the source membership/revision after factorization
    /// and immediately before publication. Failure leaves old vectors and basis.
    ///
    /// B-30 (CORPUSKIT_SPEC B-30): the first act is to find the building shadow of
    /// `lsa-v1/<wing>`, if an unfinished build left one. A build that goes on to publish
    /// resumes that generation G and publishes it, rather than beginning G + 1. Every
    /// exit that does not publish abandons the shadow. An error is rethrown only after
    /// the abandon, so the caller sees the original error.
    public func buildWingLSA(
        _ request: ScopedBuildRequest, cohort: [ScopedLSADocument],
        stillCurrent: @escaping @Sendable () async throws -> Bool
    ) async throws -> ScopedBuildReport {
        let modelID = try Self.modelID(wingID: request.wingID)
        // The Find step of CORPUSKIT_SPEC B-30: the first act, before the budget, cohort and cancellation checks.
        let building = try await vectors.buildingShadowGenerations()[modelID]
        do {
            let result = try await runWingBuild(
                request, modelID: modelID, building: building,
                cohort: cohort, stillCurrent: stillCurrent)
            if !result.completed {
                _ = try await vectors.abandonShadowGeneration(modelIDs: [modelID])
            }
            return result
        } catch {
            _ = try? await vectors.abandonShadowGeneration(modelIDs: [modelID])
            throw error
        }
    }

    /// The wing build proper. `building` is the orphan `buildWingLSA` found for this
    /// wing, or nil. This function does not abandon: a shadow it began or resumed stays
    /// building until it publishes, and `buildWingLSA` ends it on every other exit.
    private func runWingBuild(
        _ request: ScopedBuildRequest, modelID: String, building: Int64?,
        cohort: [ScopedLSADocument],
        stillCurrent: @escaping @Sendable () async throws -> Bool
    ) async throws -> ScopedBuildReport {
        let old = try await servingGeneration(modelID)
        let oldBasis = old > 0 ? try await basis.load(modelID: basisKey(modelID, old),
                                                     modelVersion: "1.1.0") : nil
        let oldLabel = oldBasis.map { CorpusContentDigest.digest($0.basis) }
        guard cohort.count <= request.maxDocuments else {
            return .init(requested: cohort.count, covered: 0, oldGeneration: oldLabel,
                         newGeneration: nil, completed: false, reason: "work_budget")
        }
        let initialCohortIsCurrent = try await stillCurrent()
        if Task.isCancelled || !initialCohortIsCurrent {
            return .init(requested: cohort.count, covered: 0, oldGeneration: oldLabel,
                         newGeneration: nil, completed: false, reason: "changed_or_cancelled")
        }
        let ordered = cohort.sorted { $0.id < $1.id }
        // The matrix is bounded, never thinned by dropping rare terms: a wing
        // whose documents x vocabulary exceeds `matrixBudget` (`maxCells` unless a
        // test binds `maxCellsForTests`) is refused with reason
        // `full_vocabulary_matrix_budget`, and the caller reports it owed.
        let (provider, vocabularySize) = Self.wingProvider(modelID: modelID, documents: ordered)
        if !Self.matrixFits(documents: ordered.count, vocabulary: vocabularySize,
                            budget: Self.matrixBudget) {
            return .init(requested: cohort.count, covered: 0, oldGeneration: oldLabel,
                         newGeneration: nil, completed: false, reason: "full_vocabulary_matrix_budget")
        }
        for document in ordered {
            if Task.isCancelled { return .init(requested: ordered.count, covered: 0,
                oldGeneration: oldLabel, newGeneration: nil, completed: false, reason: "cancelled") }
            provider.train(document: document.text)
        }
        let outcome = provider.finalize(budget: RetrainingBudget(
            maxDocuments: max(1, request.maxDocuments), maxSweeps: 30))
        guard outcome == .completed else {
            return .init(requested: ordered.count, covered: 0, oldGeneration: oldLabel,
                         newGeneration: nil, completed: false, reason: "cancelled_or_budget")
        }
        let basisBlob = provider.serializeBasis()
        let basisDigest = CorpusContentDigest.digest(basisBlob)
        var payloads: [VectorPayloadInput] = []
        for (index, document) in ordered.enumerated() {
            if let vector = provider.documentEmbedding(at: index), !vector.isEmpty {
                payloads.append(.init(itemID: document.id, vectorIndex: 1,
                                      payload: VectorPayload(floats: vector), modelID: modelID,
                                      modelVersion: provider.modelVersion, filedAt: request.now))
            }
        }
        let factoredCohortIsCurrent = try await stillCurrent()
        guard !Task.isCancelled, factoredCohortIsCurrent else {
            return .init(requested: ordered.count, covered: 0, oldGeneration: oldLabel,
                         newGeneration: nil, completed: false, reason: "changed_or_cancelled")
        }
        // Resume the owned building shadow G when one exists, or begin one. A resumed G is
        // emptied by the replaceModelVectors call below, which deletes only shadow rows.
        let shadow: Int64
        if let building {
            shadow = building
        } else {
            let allocated = try await vectors.beginShadowGeneration(modelIDs: [modelID])
            guard let begun = allocated[modelID] else { throw ScopedLSAError.generationMismatch }
            shadow = begun
        }
        // The shadow's own reference and coverage rows can belong to an unfinished attempt:
        // a resumed G, or a G that an abandoned attempt left behind, since the next begin
        // reissues that number. They are deleted before this build writes its own rows.
        let shadowKey = basisKey(modelID, shadow)
        try await counts.deleteReferences(
            modelID: shadowKey, modelVersion: provider.modelVersion, into: storage.rowStore)
        _ = try await storage.rowStore.delete(
            table: "corpus_provider_coverage",
            where: .eq(Column(table: "corpus_provider_coverage", name: "model_id"),
                       .text(shadowKey)))
        try await basis.upsert(.init(modelID: shadowKey,
                                     modelVersion: provider.modelVersion, basis: basisBlob,
                                     trainedAt: request.now, trainedChunkCount: ordered.count))
        try await counts.upsert(.init(modelID: shadowKey,
                                      modelVersion: provider.modelVersion,
                                      counts: provider.serializeCounts(),
                                      documentCount: provider.documentCount,
                                      vocabSize: provider.vocabularySize,
                                      updatedAt: request.now))
        try await vectors.replaceModelVectors(modelID: modelID, payloads)
        for document in ordered {
            try await counts.upsertReference(.init(
                modelID: shadowKey, modelVersion: provider.modelVersion,
                contentID: document.id, revision: document.revision,
                digest: document.digest, updatedAt: request.now),
                into: storage.rowStore)
        }
        try await coverage.markCovered(payloads.map {
            (contentID: $0.itemID, modelID: shadowKey, basisDigest: basisDigest)
        }, now: request.now)
        let publishedCohortIsCurrent = try await stillCurrent()
        guard !Task.isCancelled, publishedCohortIsCurrent else {
            return .init(requested: ordered.count, covered: 0, oldGeneration: oldLabel,
                         newGeneration: nil, completed: false, reason: "changed_or_cancelled")
        }
        try await vectors.publishShadowGeneration(modelIDs: [modelID])
        return .init(requested: ordered.count, covered: payloads.count,
                     oldGeneration: oldLabel, newGeneration: basisDigest,
                     completed: true, reason: payloads.count == ordered.count ? nil : "degenerate_documents")
    }
}
