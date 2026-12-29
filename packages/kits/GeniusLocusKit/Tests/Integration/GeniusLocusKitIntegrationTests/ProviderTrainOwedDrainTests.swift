import CorpusKit
import CorpusKitProviders
import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SQLite3
import Testing
@testable import GeniusLocusKit

@Suite("Provider training owed by the retrain duty", .scratchDirectory)
struct ProviderTrainOwedDrainTests {
    private let now = Date(timeIntervalSince1970: 1_750_000_001)
    private let stream = StreamID(rawValue: "corpus-provider-train")
    private let owner = OwnerCredentials(ownerIdentifier: "provider-train-duty")

    private final class ProgressCapture: @unchecked Sendable {
        private let lock = NSLock()
        private var count = 0
        func record() { lock.withLock { count += 1 } }
        var isEmpty: Bool { lock.withLock { count == 0 } }
    }

    private func provision(
        _ models: [EmbeddingModel], corpusStorage: EstateBackingStorage? = nil
    ) async throws -> (GeniusLocusKit, EstateHandle, EstateConfiguration) {
        let url = TestScratch.directory.appendingPathComponent("estate.sqlite")
        let newDatabase = try newEstateDatabase(at: url)
        let config = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url), encryptionConfig: .plaintext)
        let storage = try SQLiteStorage(configuration: config)
        let kit = GeniusLocusKit()
        let params = EstateProvisionParams(estateName: "Provider train", kind: .glk, zoomWindowLow: 1,
            zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
        let handle = try await kit.provision(newDatabase: newDatabase, storage: storage,
            corpusStorage: corpusStorage, owner: owner, params: params,
            embeddingModels: models, now: now)
        return (kit, handle, config)
    }

    private func queue(_ config: EstateConfiguration) async throws -> (SQLiteStorage, QueueKit) {
        let storage = try SQLiteStorage(configuration: config.queueSibling(filename: "queue.sqlite"))
        try await PersistenceKitBackend.openSchema(on: storage)
        return (storage, QueueKit(backend: PersistenceKitBackend(storage: storage)))
    }

    @Test(arguments: [
        (basis: false, provider: false, debt: 0),
        (basis: false, provider: true, debt: 1),
        (basis: true, provider: false, debt: 1),
        (basis: true, provider: true, debt: 1),
    ])
    func retrainDebtCountsProviderTrainOwed(_ row: (basis: Bool, provider: Bool, debt: Int)) async throws {
        let (kit, handle, config) = try await provision([.deterministic])
        if !row.provider {
            let (storage, queue) = try await queue(config)
            let claim = try #require(try await queue.drain(stream: stream, limit: 1).first)
            try await queue.reply(to: claim.job.id, status: .done, artifacts: [])
            await storage.close()
        }
        if row.basis {
            let untrained = try await attachedCorpus(kit, handle, models: CorpusEnsemble.defaultEnsemble())
            try await kit.registerCorpus(untrained, for: handle)
        }
        let corpus = try #require(await kit.corpusKits[handle])
        try #require(try await corpus.basisRetrainOwed() == row.basis)
        try #require(try await corpus.providerTrainOwed() == row.provider)
        #expect(try await kit.dutyDebt(.retrainBasis, in: handle, now: now) == row.debt)
        try await kit.close(handle)
    }

    @Test
    func removalOnlyOwedJobIsDrained() async throws {
        let (kit, handle, _) = try await provision([.deterministic])
        let corpus = try #require(await kit.corpusKits[handle])
        try #require(try await corpus.basisRetrainOwed() == false)
        try #require(try await corpus.providerTrainOwed() == true)
        let progress = ProgressCapture()
        await kit.setRebuildProgressObserver(handle) { _ in progress.record() }
        try #require(try await kit.enqueueRetrainBasis(reason: .censusDebt, in: handle, now: now))
        let report = try await kit.drainDuty(.retrainBasis, in: handle, now: now)
        #expect(report.unitsPaid == 1)
        #expect(progress.isEmpty)
        #expect(try await corpus.providerTrainOwed() == false)
        #expect(try await corpus.runProviderTrainDuty(now: now.addingTimeInterval(1)) == false)
        try await kit.close(handle)
    }

    @Test(arguments: [false, true])
    func failedOwedReadSurfacesAsError(_ drain: Bool) async throws {
        let (kit, handle, config) = try await provision([.deterministic])
        let corpus = try #require(await kit.corpusKits[handle])
        _ = try await corpus.liveEncodeContentIDs()
        try #require(try await corpus.providerTrainOwed() == true)
        if drain { try #require(try await kit.enqueueRetrainBasis(reason: .censusDebt, in: handle, now: now)) }
        guard case let .sqlite(url, _) = try config.queueSibling(filename: "queue.sqlite").backend else {
            Issue.record("Expected a SQLite queue sibling")
            return
        }
        var db: OpaquePointer?
        try #require(try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil) == SQLITE_OK)
        defer { sqlite3_close(db) }
        sqlite3_busy_timeout(db, 5_000)
        try #require(sqlite3_exec(db, "ALTER TABLE queuekit_jobs RENAME TO hidden_queuekit_jobs", nil, nil, nil) == SQLITE_OK)
        if drain {
            await #expect(throws: (any Error).self) { try await kit.drainDuty(.retrainBasis, in: handle, now: now) }
        } else {
            await #expect(throws: (any Error).self) { try await kit.dutyDebt(.retrainBasis, in: handle, now: now) }
        }
        try #require(sqlite3_exec(db, "ALTER TABLE hidden_queuekit_jobs RENAME TO queuekit_jobs", nil, nil, nil) == SQLITE_OK)
        try await kit.close(handle)
    }

    @Test
    func failedProviderReadFailsTheStatusRead() async throws {
        let (kit, handle, config) = try await provision([.deterministic])
        let corpus = try #require(await kit.corpusKits[handle])
        _ = try await corpus.liveEncodeContentIDs()
        _ = try await kit.drainStatuses(handle, now: now)
        guard case let .sqlite(url, _) = try config.queueSibling(filename: "queue.sqlite").backend else {
            Issue.record("Expected a SQLite queue sibling")
            return
        }
        var db: OpaquePointer?
        try #require(try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil) == SQLITE_OK)
        defer { sqlite3_close(db) }
        sqlite3_busy_timeout(db, 5_000)
        try #require(sqlite3_exec(db, """
            BEGIN IMMEDIATE;
            ALTER TABLE queuekit_jobs RENAME TO hidden_queuekit_jobs;
            CREATE VIEW queuekit_jobs AS
                SELECT *, abs(-9223372036854775807 - 1) AS unreadable FROM hidden_queuekit_jobs;
            COMMIT;
            """, nil, nil, nil) == SQLITE_OK)
        #expect(try await corpus.ingestQueueDepth().pending == 0)
        #expect(try await kit.basisRetrainOwed(for: handle) == false)
        await #expect(throws: (any Error).self) { try await kit.drainStatuses(handle, now: now) }
        try #require(sqlite3_exec(db, """
            BEGIN IMMEDIATE;
            DROP VIEW queuekit_jobs;
            ALTER TABLE hidden_queuekit_jobs RENAME TO queuekit_jobs;
            COMMIT;
            """, nil, nil, nil) == SQLITE_OK)
        try await kit.close(handle)
    }

    @Test(arguments: [
        (kind: DutyKind.retrainBasis, basis: true, degraded: false, outcome: DutyRetrainOutcome.completed),
        (kind: .retrainBasis, basis: true, degraded: true, outcome: .degraded),
        (kind: .retrainBasis, basis: false, degraded: false, outcome: .noRetrainRan),
        (kind: .factsBackfill, basis: true, degraded: false, outcome: .noRetrainRan),
    ])
    func drainReportsRetrainOutcome(
        _ row: (kind: DutyKind, basis: Bool, degraded: Bool, outcome: DutyRetrainOutcome)
    ) async throws {
        let (kit, handle, _) = try await provision([.deterministic])
        if row.basis {
            let untrained = try await attachedCorpus(kit, handle, models: CorpusEnsemble.defaultEnsemble())
            try await kit.registerCorpus(untrained, for: handle)
        }
        if row.degraded {
            await kit.setRetrainingBudgetOverride(RetrainingBudget(
                maxDocuments: 1, maxSweeps: 1, deadline: ContinuousClock.now.advanced(by: .seconds(-1))))
        }
        try #require(try await kit.basisRetrainOwed(for: handle) == row.basis)
        if row.kind == .retrainBasis {
            try #require(try await kit.enqueueRetrainBasis(reason: .censusDebt, in: handle, now: now))
        } else {
            try #require(try await kit.enqueueDuty(row.kind, in: handle, now: now))
        }
        let report = try await kit.drainDuty(row.kind, in: handle, now: now)
        #expect(report.jobsRun == 1)
        #expect(report.retrainOutcome == row.outcome)
        try await kit.close(handle)
    }

    @Test
    func emptyPassBacksOff() async throws {
        let (kit, handle, config) = try await provision([.deterministic])
        let corpus = try #require(await kit.corpusKits[handle])
        let (storage, queue) = try await queue(config)
        let claim = try #require(try await queue.drain(stream: stream, limit: 1).first)
        try #require(try await corpus.basisRetrainOwed() == false)
        try #require(try await corpus.providerTrainOwed() == true)
        try #require(try await kit.enqueueRetrainBasis(reason: .censusDebt, in: handle, now: now))
        let report = try await kit.drainDuty(.retrainBasis, in: handle, now: now)
        #expect(report.jobsRun == 1)
        #expect(report.unitsPaid == 0)
        #expect(report.remainingDebt == 1)
        let calm = try await kit.currentDutyCalm(.retrainBasis, in: handle)
        #expect((calm?.nextAttemptAt ?? .distantPast) > now)
        #expect(try await corpus.providerTrainOwed() == true)
        try await queue.release(claim.job.id, session: claim.sessionID)
        await storage.close()
        try await kit.close(handle)
    }

    @Test
    func completedRetrainKeepsClaimedProviderTrainOwed() async throws {
        let (kit, handle, config) = try await provision([.deterministic])
        let corpus = try await attachedCorpus(kit, handle, models: CorpusEnsemble.defaultEnsemble())
        try await kit.registerCorpus(corpus, for: handle)
        let (storage, queue) = try await queue(config)
        let claim = try #require(try await queue.drain(stream: stream, limit: 1).first)
        try #require(try await corpus.basisRetrainOwed() == true)
        try #require(try await corpus.providerTrainOwed() == true)
        for _ in 0..<2 {
            try #require(try await kit.dutyDebt(.retrainBasis, in: handle, now: now) == 1)
        }
        try #require(try await kit.enqueueRetrainBasis(reason: .censusDebt, in: handle, now: now))
        let report = try await kit.drainDuty(.retrainBasis, in: handle, now: now)
        #expect(report.unitsPaid == 1)
        #expect(try await corpus.basisRetrainOwed() == false)
        #expect(try await kit.dutyDebt(.retrainBasis, in: handle, now: now) == 1)
        try await queue.release(claim.job.id, session: claim.sessionID)
        await storage.close()
        try await kit.close(handle)
    }

    @Test(arguments: [false, true])
    func aRetrainDrainTheEstateClosedUnderThrowsEstateNotOpenAndCommitsNothing(reopened: Bool) async throws {
        let corpusStorage = makeInMemoryStorage()
        let (kit, handle, config) = try await provision(
            [.deterministic], corpusStorage: EstateBackingStorage(storage: corpusStorage, newDatabase: nil))
        let provider = FirstEmbedHookProvider { [owner, now] in
            try await kit.close(handle)
            if reopened {
                _ = try await kit.open(storage: SQLiteStorage(configuration: config), owner: owner, now: now)
            }
        }
        let corpus = try await attachedCorpus(kit, handle, models: [.lsa(provider: provider)], storage: corpusStorage)
        try await corpus.reconcileConfiguredProviders(now: now)
        try await kit.registerCorpus(corpus, for: handle)
        try #require(try await corpus.basisRetrainOwed() == false)
        try #require(try await corpus.providerTrainOwed() == true)
        try #require(try await kit.enqueueRetrainBasis(reason: .censusDebt, in: handle, now: now))

        await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
            try await kit.drainDuty(.retrainBasis, in: handle, now: now)
        }

        try #require(await provider.hookFinished)
        #expect(await kit.recallGenerations[handle] == nil)
        let (storage, queue) = try await queue(config)
        #expect(try await queue.inFlightCount(stream: DutyKind.retrainBasis.streamID) == 1)
        #expect(try await corpus.providerTrainOwed() == true)
        await storage.close()
        if reopened { try await kit.close(handle) }
    }
}
