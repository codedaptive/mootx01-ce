// ContentDrainBusyStoreTests: backoff tests. The suite and its traits are declared in ContentDrainBusyStoreTests.swift.
// Past 150 lines: the busy-store backoff, from busy detection and the 50 ms to 2 s doubling to the drain worker's progress and wait; six tests of one backoff rule.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import Synchronization
import Testing
import CorpusKitTestSupport
@testable import CorpusKit

extension ContentDrainBusyStoreTests {
    @Test("busy detection reads SQLite's own messages, wrapped or bare")
    func busyDetection() {
        #expect(CorpusContentEngine.isStoreBusy(Self.busyStoreError))
        #expect(CorpusContentEngine.isStoreBusy(
            StorageError.backendError(underlying: "step: database table is locked")))
        #expect(CorpusContentEngine.isStoreBusy(
            CorpusKitError.storeUnavailable("content index: database is locked")))
        #expect(!CorpusContentEngine.isStoreBusy(Self.brokenStoreError))
        #expect(!CorpusContentEngine.isStoreBusy(CorpusKitError.staleRevision("x")))
    }

    @Test("busy backoff doubles from 50 ms to the 2 s ceiling")
    func busyBackoffSequence() {
        var pause: Duration?
        var seen: [Int] = []
        for _ in 0..<8 {
            let next = CorpusContentEngine.nextBusyBackoff(after: pause)
            seen.append(Int(next / .milliseconds(1)))
            pause = next
        }
        #expect(seen == [50, 100, 200, 400, 800, 1600, 2000, 2000])
    }

    @Test("the drain worker backs off and indexes once the store clears")
    func workerBacksOffThenIndexes() async throws {
        let f = try await BusyFixture.make(mountWorker: true)
        let calls = CallCounter()
        await engine(f)._armIngestFailureHook { _ in
            if calls.next() < 2 { throw Self.busyStoreError }
        }
        let queue = try #require(await f.engine.ingestQueue)
        let completions = try queueTerminalEvents(queue)
        let started = ContinuousClock.now
        try await f.enqueueUpsert()
        try await awaitTerminalJobs(completions, stream: CorpusContentEngine.encodeStreamID)
        try await f.engine.publishVectorIndex()
        // Two busy passes pause 50 ms then 100 ms before the third succeeds.
        #expect(ContinuousClock.now - started >= .milliseconds(150))
        #expect(calls.count == 3)
        #expect(try await f.isIndexed())
        #expect(try await f.engine.ingestBlockedOwed() == 0)
        await f.engine.dropIngestQueue()
    }

    @Test("busy deferrals and same-content holds do not advance drain progress")
    func busyPassAdvancesNoProgress() async throws {
        let f = try await BusyFixture.make()
        let calls = CallCounter()
        await engine(f)._armIngestFailureHook { _ in
            _ = calls.next()
            throw Self.busyStoreError
        }
        try await f.enqueueUpsert()
        // Held behind the busy upsert for the same content.
        try await f.engine.enqueueChange(
            .remove(id: f.record.id, revision: f.record.revision + 1),
            cursor: nil, writeInstant: f.now.addingTimeInterval(1))
        // Independent content, busy in its own right.
        try await f.engine.enqueueChange(
            .remove(id: "drawer-independent", revision: 1),
            cursor: nil, writeInstant: f.now.addingTimeInterval(2))

        for passNumber in 1...2 {
            let before = drainProgress(f)
            let pass = try await f.engine.drainContentPassOnce()
            #expect(pass.claimed == 3 && pass.deferredBusy == 3, "pass \(passNumber)")
            #expect(drainProgress(f) &- before == 0,
                    "pass \(passNumber): a pass whose every job is deferred or held completes nothing, so its batch phases are not progress either")
        }
        #expect(calls.count == 4, "the held remove is never attempted")
        let depth = try await f.depth()
        #expect(depth.pending == 3 && depth.inFlight == 0)
    }

    @Test("a pass with completed work still advances progress through its batch phases")
    func completedWorkAdvancesBatchPhases() async throws {
        let f = try await BusyFixture.make(id: "drawer-phase-progress")
        await engine(f)._armIngestFailureHook { id in
            if id == "drawer-elsewhere" { throw Self.busyStoreError }
        }
        try await f.enqueueUpsert()
        try await f.engine.enqueueChange(
            .remove(id: "drawer-elsewhere", revision: 1),
            cursor: nil, writeInstant: f.now.addingTimeInterval(1))

        var before = drainProgress(f)
        var pass = try await f.engine.drainContentPassOnce()
        #expect(pass.claimed == 2 && pass.deferredBusy == 1)
        #expect(try await f.isIndexed(), "the upsert completed and committed")
        #expect(drainProgress(f) &- before == 5,
                "one encoded record plus the four batch phase boundaries; the busy remove adds nothing")

        await engine(f)._armIngestFailureHook(nil)
        before = drainProgress(f)
        pass = try await f.engine.drainContentPassOnce()
        #expect(pass.claimed == 1 && pass.deferredBusy == 0)
        #expect(drainProgress(f) &- before == 5,
                "the completed remove plus the four batch phase boundaries")
        #expect(try await f.completedCount() == 2)
    }

    /// The shipping wait against a store that stays busy: a 600 ms window spans
    /// the initial 50, 100 and 200 ms backoffs. Those busy passes complete nothing;
    /// the wait must time out rather than re-arm on them.
    /// Bounded: a wait still re-arming after 10 s is the failure, and the
    /// cancellation that follows ends it within one poll.
    @Test("a store busy on every pass times out the drain wait instead of re-arming it")
    func busyPassesDoNotReArmTheWait() async throws {
        let f = try await BusyFixture.make(id: "drawer-always-busy", mountWorker: true)
        let calls = CallCounter()
        await engine(f)._armIngestFailureHook { _ in
            _ = calls.next()
            throw Self.busyStoreError
        }
        try await f.enqueueUpsert()
        await withTaskGroup(of: Void.self) { group in
            group.addTask {
                for await _ in calls.changes.stream { return }
            }
            group.addTask { try? await Task.sleep(for: .seconds(10)) }
            _ = await group.next()
            group.cancelAll()
        }
        try #require(calls.count > 0, "the worker met the busy store")

        let progressBefore = drainProgress(f)
        let callsBefore = calls.count
        let engine = f.engine
        let outcome = await withTaskGroup(of: DrainWaitOutcome.self) { group in
            group.addTask {
                do {
                    try await engine.awaitIngestDrain(timeout: .milliseconds(600))
                    return .drained
                } catch {
                    if case .drainTimeout? = error as? CorpusKitError { return .timedOut }
                    return .failed(String(describing: error))
                }
            }
            group.addTask {
                try? await Task.sleep(for: .seconds(10))
                return .stillWaiting
            }
            let first = await group.next() ?? .stillWaiting
            group.cancelAll()
            return first
        }
        let busyAttempts = calls.count - callsBefore
        let advanced = drainProgress(f) &- progressBefore
        await f.engine.dropIngestQueue()

        #expect(busyAttempts >= 1, "the worker kept meeting the busy store during the wait")
        #expect(outcome == .timedOut,
                "outcome \(outcome) after \(busyAttempts) busy attempts and \(advanced) progress ticks")
        #expect(advanced == 0, "busy passes are not drain progress")
    }
}
