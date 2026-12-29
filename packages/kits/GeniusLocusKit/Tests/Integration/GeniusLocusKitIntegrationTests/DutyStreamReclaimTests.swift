import CorpusKit
import Dispatch
import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import Testing
@testable import GeniusLocusKit

@Suite("Duty stream reclaim and resident retraining", .scratchDirectory)
struct DutyStreamReclaimTests {
    @Test(arguments: ["holderAbsent", "holderStale", "holderLive", "holderAbsentFirstDrain"])
    func reclaimDutyClaimAtMount(holder: String) async throws {
        let root = TestScratch.directory
        let url = root.appendingPathComponent("estate.sqlite")
        let owner = OwnerCredentials(ownerIdentifier: "duty-reclaim")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url)))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: factOffNow)
        let first = GeniusLocusKit()
        let firstHandle = try await first.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: factOffNow)
        let now = Date()
        #expect(try await first.enqueueRetrainBasis(reason: .censusDebt, in: firstHandle, now: now))
        let (queue, _) = try await first.ensureDreamingQueue(for: firstHandle)
        try #require(try await queue.drain(stream: DutyKind.retrainBasis.streamID, limit: 1).count == 1)
        #expect(try await queue.inFlightCount(stream: DutyKind.retrainBasis.streamID) == 1)
        try await first.close(firstHandle)

        let lease = DrainLease(directory: root, stream: "duty-claim-retrain-basis", instanceToken: "foreign-holder")
        let foreign = holder == "holderStale" || holder == "holderLive"
        if foreign {
            let acquiredAt = holder == "holderStale" ? now.addingTimeInterval(-DrainLease.defaultTTL - 60) : Date()
            try #require(lease.tryAcquire(now: acquiredAt))
        }
        let heartbeatQueue = DispatchQueue(label: "duty-claim-heartbeat")
        let timer = DispatchSource.makeTimerSource(queue: heartbeatQueue)
        if holder == "holderLive" {
            timer.schedule(deadline: .now(), repeating: .seconds(1))
            timer.setEventHandler { lease.heartbeat(now: Date()) }
        }
        timer.resume()
        defer {
            timer.cancel()
            heartbeatQueue.sync {}
            if foreign { lease.release() }
        }
        let secondStorage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url)))
        let second = GeniusLocusKit()
        let secondHandle = try await second.open(storage: secondStorage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        let live = holder == "holderLive"
        // The first call on the fresh open is the drain itself: its mount must still reclaim its own stream.
        if holder != "holderAbsentFirstDrain" {
            let (mounted, _) = try await second.ensureDreamingQueue(for: secondHandle)
            #expect(try await mounted.inFlightCount(stream: DutyKind.retrainBasis.streamID) == (live ? 1 : 0))
            #expect(try await mounted.pendingCount(stream: DutyKind.retrainBasis.streamID) == (live ? 0 : 1))
        }
        let report = try await second.drainDuty(.retrainBasis, in: secondHandle, now: Date())
        #expect(report.jobsRun == (live ? 0 : 1))
        if live { #expect(report.leaseHeld) }
        let (drained, _) = try await second.ensureDreamingQueue(for: secondHandle)
        #expect(try await drained.inFlightCount(stream: DutyKind.retrainBasis.streamID) == (live ? 1 : 0))
        try await second.close(secondHandle)
    }

    @Test
    func retrainJobQueuedBeforeReopenRunsAsCensusDebt() async throws {
        let url = TestScratch.directory.appendingPathComponent("estate.sqlite")
        let owner = OwnerCredentials(ownerIdentifier: "duty-reopen-reason")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url)))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: factOffNow)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: factOffNow)
        let now = Date()
        try #require(try await kit.enqueueRetrainBasis(reason: .vocabularyDrift, in: handle, now: now))
        try await kit.close(handle)

        let reopenedStorage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url)))
        let reopened = try await kit.open(
            storage: reopenedStorage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        try #require(await kit.pendingRetrainReasons[reopened] == nil)
        let report = try await kit.drainDuty(.retrainBasis, in: reopened, now: Date())
        #expect(report.jobsRun == 1)
        #expect(report.unitsPaid == 0)
        #expect(report.retrainOutcome == .noRetrainRan)
        try await kit.close(reopened)
    }

    @Test(arguments: ["retrainOwed", "retrainNotOwed", "retrainOwedAgainAfterGrowth", "directRetrainSettlesCensus", "retrainBeforeFirstCensusRead"])
    func residentQueuesOwedRetrain(state: String) async throws {
        let now = Date()
        let owed = state != "retrainNotOwed"
        let (kit, handle) = try await openRetrainEstate(TestScratch.directory, owed: owed, now: now)
        try #require(try await kit.basisRetrainOwed(for: handle) == owed)
        if state == "directRetrainSettlesCensus" {
            try #require(try await kit.dutyDebt(.retrainBasis, in: handle, now: now) == 1)
            // Fold the captures before reindexing so they cannot invalidate the cached reading afterwards.
            try #require(try await kit.dutyDebt(.retrainBasis, in: handle, now: now) == 1)
            try #require(try await kit.reindexCorpus(handle: handle, now: now))
            #expect(try await kit.dutyDebt(.retrainBasis, in: handle, now: now) == 0)
            try await kit.close(handle)
            return
        }
        if state == "retrainBeforeFirstCensusRead" {
            try #require(try await kit.reindexCorpus(handle: handle, now: now))
        } else {
            #expect(DutyKind.residentDuties.contains(.retrainBasis))
            try await kit.enqueueOwedDuties(in: handle, now: now)
            let (queue, _) = try await kit.ensureDreamingQueue(for: handle)
            #expect(try await queue.pendingCount(stream: DutyKind.retrainBasis.streamID) == (owed ? 1 : 0))
            if owed {
                let report = try await kit.drainDuty(.retrainBasis, in: handle, now: now)
                #expect(report.jobsRun == 1)
                #expect(report.unitsPaid == 1)
            }
            if state == "retrainOwedAgainAfterGrowth" {
                #expect(try await kit.dutyDebt(.retrainBasis, in: handle, now: now) == 0)
                try await kit.enqueueOwedDuties(in: handle, now: now)
                #expect(try await queue.pendingCount(stream: DutyKind.retrainBasis.streamID) == 0)
            }
        }
        if state == "retrainOwedAgainAfterGrowth" || state == "retrainBeforeFirstCensusRead" {
            let later = now.addingTimeInterval(1)
            let frames = (0..<25).map { i in
                CaptureFrame(content: "later growth \(i) tide ferry orchard",
                    channel: .typed, room: "growth", latticeAnchor: .udc("000"),
                    addedBy: "drain", embeddingModelID: "deterministic", sensitivity: .normal, wing: "bench")
            }
            let drawers = try await kit.captureBatch(handle, frames, now: later)
            let corpus = try #require(await kit.corpusKits[handle])
            for drawer in drawers {
                try #require(try await corpus.indexContentStructural(id: drawer.id, now: later))
            }
            try #require(try await kit.basisRetrainOwed(for: handle))
            if state == "retrainBeforeFirstCensusRead" {
                #expect(try await kit.dutyDebt(.retrainBasis, in: handle, now: later) == 1)
            }
            try await kit.enqueueOwedDuties(in: handle, now: later)
            let (queue, _) = try await kit.ensureDreamingQueue(for: handle)
            #expect(try await queue.pendingCount(stream: DutyKind.retrainBasis.streamID) == 1)
        }
        try await kit.close(handle)
    }

    @Test
    func degradedRetrainStaysOwed() async throws {
        let now = Date()
        let (kit, handle) = try await openRetrainEstate(TestScratch.directory, owed: true, now: now)
        try #require(try await kit.basisRetrainOwed(for: handle))
        await kit.setRetrainingBudgetOverride(RetrainingBudget(
            maxDocuments: 1, maxSweeps: 1, deadline: ContinuousClock.now.advanced(by: .seconds(-1))))
        do {
            try #require(try await kit.enqueueRetrainBasis(reason: .censusDebt, in: handle, now: now))
            let report = try await kit.drainDuty(.retrainBasis, in: handle, now: now)
            #expect(report.jobsRun == 1)
            #expect(report.unitsPaid == 0)
            #expect(report.remainingDebt == 1)
            try await kit.enqueueOwedDuties(in: handle, now: now)
            let (queue, _) = try await kit.ensureDreamingQueue(for: handle)
            #expect(try await queue.pendingCount(stream: DutyKind.retrainBasis.streamID) == 0)
        } catch {
            await kit.setRetrainingBudgetOverride(nil)
            throw error
        }
        await kit.setRetrainingBudgetOverride(nil)
        try await kit.close(handle)
    }
}
