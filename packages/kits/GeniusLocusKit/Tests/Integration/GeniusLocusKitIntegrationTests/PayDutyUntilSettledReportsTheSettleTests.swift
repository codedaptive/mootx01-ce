import CorpusKit
import CorpusKitProviders
import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
@testable import GeniusLocusKit

@Suite(.scratchDirectory)
struct PayDutyUntilSettledReportsTheSettleTests {
    @Test(arguments: [
        (kind: DutyKind.retrainBasis, basis: true, degraded: false, wing: false,
         outcome: DutyRetrainOutcome.completed, units: 1, jobs: 1),
        (kind: .retrainBasis, basis: true, degraded: true, wing: false,
         outcome: .degraded, units: 0, jobs: 1),
        (kind: .retrainBasis, basis: false, degraded: false, wing: false,
         outcome: .noRetrainRan, units: 1, jobs: 1),
        (kind: .wingLexicon, basis: false, degraded: false, wing: true,
         outcome: .noRetrainRan, units: 1, jobs: 1),
    ])
    func payDutyUntilSettledReportsTheSettle(
        _ row: (kind: DutyKind, basis: Bool, degraded: Bool, wing: Bool,
                outcome: DutyRetrainOutcome, units: Int, jobs: Int)
    ) async throws {
        let kit = GeniusLocusKit()
        let handle: EstateHandle
        let now = row.wing ? fixedReferenceTime : Date(timeIntervalSince1970: 1_750_000_001)
        if row.wing {
            let owner = OwnerCredentials(ownerIdentifier: "lexicon-settle-owner")
            let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
            handle = try await kit.open(storage: storage, owner: owner, now: now)
            let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
            try await storage.migrate(to: WingLexiconStore.payloadSchemaDeclaration)
            try await kit.registerCorpus(corpus, for: handle)
            for text in ["the api timeout is thirty seconds", "the api retries twice on timeout",
                         "grocery list apples and oranges", "the retry policy waits one second"] {
                let frame = CaptureFrame(content: text, channel: .typed, room: "lexicon-settle-tests",
                    latticeAnchor: .udc("000"), addedBy: "lexicon-settle-tests", embeddingModelID: "test-model-v1")
                let drawer = try await kit.capture(handle, frame, now: now)
                try await corpus.indexContent(id: drawer.id, now: now)
            }
        } else {
            let url = TestScratch.directory.appendingPathComponent("estate.sqlite")
            let newDatabase = try newEstateDatabase(at: url)
            let config = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url), encryptionConfig: .plaintext)
            let storage = try SQLiteStorage(configuration: config)
            let params = EstateProvisionParams(estateName: "Provider train", kind: .glk, zoomWindowLow: 1,
                zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
            handle = try await kit.provision(newDatabase: newDatabase, storage: storage,
                owner: OwnerCredentials(ownerIdentifier: "provider-train-duty"), params: params,
                embeddingModels: [.deterministic], now: now)
            if row.basis {
                let corpus = try await attachedCorpus(kit, handle, models: CorpusEnsemble.defaultEnsemble())
                try await kit.registerCorpus(corpus, for: handle)
            }
            if row.degraded {
                await kit.setRetrainingBudgetOverride(RetrainingBudget(
                    maxDocuments: 1, maxSweeps: 1, deadline: ContinuousClock.now.advanced(by: .seconds(-1))))
            }
            try #require(try await kit.basisRetrainOwed(for: handle) == row.basis)
        }
        let report = try await kit.payDutyUntilSettled(row.kind, in: handle, now: now)
        #expect(report.retrainOutcome == row.outcome)
        #expect(report.unitsPaid == row.units)
        #expect(report.jobsRun == row.jobs)
        try await kit.close(handle)
    }

    @Test(arguments: [(units: 3, jobs: 2, outcome: DutyRetrainOutcome.noRetrainRan)])
    func payDutyUntilSettledReportsMultiplePasses(
        _ row: (units: Int, jobs: Int, outcome: DutyRetrainOutcome)
    ) async throws {
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let (kit, handle) = try await openBareEstate()
        let estate = try await kit.estate(for: handle)
        for content in ["Sanjay loves painting in Brazil and runs marathons in Rio.",
                        "Priya reviewed the Geneva contract with Sarah.",
                        "Maria manages the Falcon deployment in London.",
                        "Tomas visited Berlin with Anna last spring.",
                        "Kenji leads the Orion project in Tokyo."] {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: content, channel: .typed, room: "backfill", latticeAnchor: .udc("000"),
                addedBy: "ssc-backfill-test", embeddingModelID: "test-model-v1"), now: now)
            try #require(try await estate.getDrawers(ids: [drawer.id]).first?.sscFacts != nil,
                         "fixture content anchors facts: \(content)")
            _ = try await estate.setSSCFacts(nil, for: drawer.id, now: now)
        }
        try await GeniusLocusKit.$factsBackfillPageSize.withValue(2) {
            try #require(try await kit.enqueueDuty(.factsBackfill, in: handle, now: now))
            let first = try await kit.drainDuty(.factsBackfill, in: handle, now: now)
            try #require(first.unitsPaid == 2)
            let report = try await kit.payDutyUntilSettled(.factsBackfill, in: handle, now: now.addingTimeInterval(1))
            #expect(report.madeProgress)
            #expect(report.remainingDebt == 0)
            #expect(report.unitsPaid == row.units)
            #expect(report.jobsRun == row.jobs)
            #expect(report.retrainOutcome == row.outcome)
        }
        try await kit.close(handle)
    }
}
