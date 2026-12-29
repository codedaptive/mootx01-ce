import CorpusKit
import CorpusKitProviders
import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit

struct RetrainBasisReasonTests {
    private let now = Date(timeIntervalSince1970: 1_750_000_001)

    private func provision() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let params = EstateProvisionParams(
            estateName: "Retrain basis reason", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage), storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "retrain-basis-reason"), params: params,
            embeddingModels: [.deterministic], now: now)
        let corpus = try #require(await kit.corpusKits[handle])
        while try await corpus.runProviderTrainDuty(now: now) {}
        try #require(try await kit.dutyDebt(.retrainBasis, in: handle, now: now) == 0)
        return (kit, handle)
    }

    @Test(arguments: [
        (reasons: [RetrainBasisReason.censusDebt], debt: false, outcome: DutyRetrainOutcome.noRetrainRan),
        (reasons: [.vocabularyDrift], debt: false, outcome: .completed),
        (reasons: [.censusDebt, .vocabularyDrift], debt: false, outcome: .completed),
        (reasons: [.censusDebt], debt: true, outcome: .completed),
    ])
    func enqueueRetrainBasisReasonsDetermineDrain(
        _ row: (reasons: [RetrainBasisReason], debt: Bool, outcome: DutyRetrainOutcome)
    ) async throws {
        let (kit, handle) = try await provision()
        if row.debt {
            let corpus = try await attachedCorpus(kit, handle, models: CorpusEnsemble.defaultEnsemble())
            try await kit.registerCorpus(corpus, for: handle)
            try #require(try await kit.basisRetrainOwed(for: handle))
            try #require(try await kit.dutyDebt(.retrainBasis, in: handle, now: now) > 0)
        }
        let enqueueTime = now.addingTimeInterval(3_600)
        let first = try #require(row.reasons.first)
        try #require(try await kit.enqueueRetrainBasis(reason: first, in: handle, now: enqueueTime))
        for reason in row.reasons.dropFirst() {
            _ = try await kit.enqueueRetrainBasis(reason: reason, in: handle, now: enqueueTime)
        }
        let report = try await kit.drainDuty(.retrainBasis, in: handle, now: enqueueTime.addingTimeInterval(3_600))
        #expect(report.jobsRun == 1)
        #expect(report.retrainOutcome == row.outcome)
        try await kit.close(handle)
    }

    @Test
    func enqueueDutyRequiresRetrainBasisReason() async throws {
        let (kit, handle) = try await provision()
        let later = now.addingTimeInterval(3_600)
        await #expect(throws: GeniusLocusKitError.retrainBasisReasonRequired) {
            try await kit.enqueueDuty(.retrainBasis, in: handle, now: later)
        }
        let report = try await kit.drainDuty(.retrainBasis, in: handle, now: later.addingTimeInterval(3_600))
        #expect(report.jobsRun == 0)
        try await kit.close(handle)
    }
}
