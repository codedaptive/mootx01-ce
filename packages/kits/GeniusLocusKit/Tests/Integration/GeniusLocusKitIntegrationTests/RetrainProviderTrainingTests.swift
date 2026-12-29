import CorpusKit
import CorpusKitProviders
import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import Testing
@testable import GeniusLocusKit

@Suite("Provider training after a retrain", .scratchDirectory)
struct RetrainProviderTrainingTests {
    enum RetrainPath: Sendable { case noReindex, reindexCorpus, degradedReindex, retrainBasisDuty }

    @Test("a completed or degraded reindexCorpus leaves no queued provider training", arguments: [
        (path: RetrainPath.noReindex, models: [EmbeddingModel.deterministic], pending: true),
        (path: RetrainPath.reindexCorpus, models: [EmbeddingModel.deterministic], pending: false),
        (path: RetrainPath.degradedReindex, models: CorpusEnsemble.defaultEnsemble(), pending: false),
        (path: RetrainPath.retrainBasisDuty, models: CorpusEnsemble.defaultEnsemble(), pending: false),
    ])
    func reindexRunsQueuedProviderTraining(
        _ row: (path: RetrainPath, models: [EmbeddingModel], pending: Bool)
    ) async throws {
        let now = Date(timeIntervalSince1970: 1_750_000_001)
        let (kit, handle) = try await openDrainEstate(
            TestScratch.directory, drawers: 0, embeddingModels: [.deterministic], now: now)
        try await kit.registerCorpus(attachedCorpus(kit, handle, models: row.models), for: handle)
        let corpus = try #require(await kit.corpusKits[handle])
        switch row.path {
        case .noReindex: break
        case .reindexCorpus:
            #expect(try await kit.reindexCorpus(handle: handle, now: now))
        case .degradedReindex:
            await kit.setRetrainingBudgetOverride(RetrainingBudget(
                maxDocuments: 1, maxSweeps: 1, deadline: ContinuousClock.now.advanced(by: .seconds(-1))))
            try #require(try await corpus.providerTrainOwed())
            #expect(try await kit.reindexCorpus(handle: handle, now: now) == false)
            #expect(try await kit.dutyDebt(.retrainBasis, in: handle, now: now) == 1)
        case .retrainBasisDuty:
            try #require(try await kit.basisRetrainOwed(for: handle))
            #expect(try await kit.enqueueRetrainBasis(reason: .censusDebt, in: handle, now: now))
            #expect(try await kit.drainDuty(.retrainBasis, in: handle, now: now).unitsPaid == 1)
        }
        #expect(try await corpus.runProviderTrainDuty(now: now.addingTimeInterval(1)) == row.pending)
        try await kit.close(handle)
    }

    /// A provider-training failure after a completed retrain leaves provider work owed.
    @Test
    func providerTrainingFailureThrowsAfterCompletedRetrain() async throws {
        let now = Date(timeIntervalSince1970: 1_750_000_001)
        let (kit, handle) = try await openDrainEstate(
            TestScratch.directory, drawers: 0, embeddingModels: CorpusEnsemble.defaultEnsemble(), now: now)
        let corpus = try #require(await kit.corpusKits[handle])
        let frames = (0..<25).map { i in
            CaptureFrame(content: "orchard passage \(i) harbor tide lantern", channel: .typed,
                room: "growth", latticeAnchor: .udc("000"), addedBy: "retrain-test",
                embeddingModelID: "deterministic", sensitivity: .normal, wing: "bench")
        }
        let drawers = try await kit.captureBatch(handle, frames, now: now)
        for drawer in drawers {
            try #require(try await corpus.indexContentStructural(id: drawer.id, now: now))
        }
        let erased = try #require(try await kit.captureBatch(handle, [
            CaptureFrame(content: "orchard passage erased mid-expunge", channel: .typed,
                room: "growth", latticeAnchor: .udc("000"), addedBy: "retrain-test",
                embeddingModelID: "deterministic", sensitivity: .normal, wing: "bench"),
        ], now: now).first)
        try #require(try await corpus.indexContentStructural(id: erased.id, now: now))
        _ = try await kit.estate(for: handle).expunge(
            rowID: erased.id, reason: "interrupted expunge", confirmation: true, now: now)
        try #require(try await corpus.indexedContentIDs().contains(erased.id))
        try #require(try await corpus.providerTrainOwed())
        try #require(try await kit.basisRetrainOwed(for: handle))
        await corpus._armBackfillFaultHook { _, _ in
            throw StorageError.backendUnavailable(reason: "INJECTED_PROVIDER_TRAIN_FAILURE")
        }

        #expect(try await kit.enqueueRetrainBasis(reason: .vocabularyDrift, in: handle, now: now))
        do {
            _ = try await kit.drainDuty(.retrainBasis, in: handle, now: now)
            Issue.record("expected the provider training failure")
        } catch GeniusLocusKitError.underlyingEstateFailure(let reason) {
            #expect(reason.contains("INJECTED_PROVIDER_TRAIN_FAILURE"))
        }
        #expect(await kit.lastReindexCompleted[handle] == true)
        #expect(try await kit.basisRetrainOwed(for: handle) == false)
        #expect(try await corpus.providerTrainOwed())
        try await kit.close(handle)
    }
}
