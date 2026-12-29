// CloudKitSchedulerDropTests.swift
//
// A released CloudKit engine ends its poll loop. With `enablePolling: true`, `enable()`
// starts an AdaptivePollScheduler, and that scheduler's loop runs until it is stopped.
// `disable()` stops it. When the engine is released without `disable()`, the scheduler
// must be released too, and the sleep its loop is suspended in must be cancelled, so the
// loop ends and no further poll begins.
//
//   1. releasedPollingEngineEndsItsPollLoop: enable with polling, then release the engine
//      with no disable(). The scheduler must deallocate, its in-flight sleep must be
//      cancelled, and no poll iteration may begin after the release.
//   2. disabledPollingEngineEndsItsPollLoop: enable with polling, disable, release. The same
//      must hold. This is the control: disable() is not part of the release fix.
//   3. releasedSchedulerEndsItsLoop: a scheduler the test owns, started and then released
//      with no stop(). Its deallocation must cancel the sleep its loop is suspended in.
//
// The seam is a blocking sleeper. Its sleep never returns on its own, so a test cannot pass
// by waiting and seeing nothing: the loop ends only when its scheduler is released or stopped
// and the sleep is cancelled. Tests 1 and 2 inject the sleep through the engine's internal
// `schedulerSleep:` initialiser, a test seam. Test 3 passes it as the scheduler's public
// `sleep:` argument.
//
// Entry point: the shipped CloudKitSyncEngine.enable and disable, against the CloudZoneFake
// cloud. Every positive wait polls in 20 ms steps and is bounded at 30 seconds; it returns as
// soon as its condition holds, and a wait that times out becomes a failed expectation, never a
// suspended test. The no-further-poll check is a fixed 100 ms settle. A scheduler that
// survives its release is stopped after its counts are read, so a failed run does not leave
// a sleep behind.

import Testing
import Foundation
import Synchronization
@testable import ConvergenceKitCloudKitTestSupport
@testable import ConvergenceKitCloudKit
import ConvergenceKit
import PersistenceKit

/// A sleep that never returns on its own. It counts the sleeps that began and the ones
/// that were cancelled. Only cancellation ends one.
private final class BlockingSchedulerSleeper: Sendable {
    private struct Counts: Sendable {
        var entered = 0
        var cancelled = 0
    }

    private let counts = Mutex<Counts>(Counts())

    var entered: Int { counts.withLock { $0.entered } }
    var cancelled: Int { counts.withLock { $0.cancelled } }

    /// The injected sleep: count the entry, then suspend for an hour. A cancellation is
    /// counted once and rethrown, so the scheduler's sleep sub-task exits.
    func sleep(_ duration: Duration) async throws {
        counts.withLock { $0.entered += 1 }
        do {
            try await Task.sleep(for: .seconds(3600))
        } catch is CancellationError {
            counts.withLock { $0.cancelled += 1 }
            throw CancellationError()
        }
    }
}

/// Polls `condition` every 20 ms for at most 30 seconds. Returns whether it held.
/// The bound only turns a failure into a false result; a held condition returns at once.
private func pollUntilHeld(_ condition: () -> Bool) async throws -> Bool {
    let deadline = ContinuousClock.now.advanced(by: .seconds(30))
    while !condition() {
        if ContinuousClock.now >= deadline { return false }
        try await Task.sleep(for: .milliseconds(20))
    }
    return true
}

// .serialized: each test runs a poll loop on the async runtime and times its waits by the
// clock; serializing keeps the three from competing for the runtime.
@Suite("CloudKit: a released poll loop ends", .serialized)
struct CloudKitSchedulerDropTests {

    private func makeManifest() -> SyncManifest {
        SyncManifest(
            kitID: "TestKit",
            schemaVersion: 1,
            zoneIdentifier: "zone-test",
            tables: [SyncedTable(name: "items", primaryKeyColumn: "id",
                                 conflictPolicy: .lastWriterWinsByHLC)]
        )
    }

    /// Runs one polling engine up to its first sleep, optionally disables it, then releases
    /// it. Returns what the release did: whether the scheduler was released, how many sleeps
    /// were cancelled by then, and the sleep count at the release and after a settle.
    private func releasePollingEngine(disableFirst: Bool) async throws -> (
        released: Bool, cancelled: Int, enteredAtRelease: Int, enteredAfterSettle: Int
    ) {
        let sleeper = BlockingSchedulerSleeper()
        let storage = try await TwoEstateFixture.makeStorage()
        var engine: CloudKitSyncEngine? = CloudKitSyncEngine(
            containerIdentifier: nil, enablePolling: true, schedulerSleep: sleeper.sleep
        )
        await engine?.stateActor.setTestDatabase(CloudZoneFake())
        try await engine?.enable(manifest: makeManifest(), storage: storage)
        let started = try await pollUntilHeld { sleeper.entered >= 1 }
        try #require(started, "the poll loop must reach its first sleep")

        weak let scheduler: AdaptivePollScheduler? = await engine?.pollSchedulerForTesting()
        try #require(scheduler != nil, "an enabled polling engine must hold a scheduler")

        if disableFirst {
            try await engine?.disable()
        }
        engine = nil
        let released = try await pollUntilHeld { scheduler == nil }
        // The deinit cancels the sleep, but the sleep's catch runs on another executor, so its
        // count can arrive after the scheduler is gone. Wait for it, bounded, before reading it.
        // A timeout leaves the count below one, which the caller's `cancelled >= 1` reports.
        _ = try await pollUntilHeld { sleeper.cancelled >= 1 }
        let cancelled = sleeper.cancelled
        let enteredAtRelease = sleeper.entered
        try await Task.sleep(for: .milliseconds(100))
        let enteredAfterSettle = sleeper.entered
        // Stops a scheduler that survived the release, after its counts are read, so its
        // blocked sleep does not outlive the test. Nil when the scheduler was released.
        await scheduler?.stop()
        return (released, cancelled, enteredAtRelease, enteredAfterSettle)
    }

    @Test("a released polling engine releases its scheduler and ends its poll loop")
    func releasedPollingEngineEndsItsPollLoop() async throws {
        // Pins: releasing a polling engine without disable() releases its scheduler. The
        // release cancels the sleep the loop is suspended in, and no poll begins after it.
        let outcome = try await releasePollingEngine(disableFirst: false)
        #expect(outcome.released,
                "releasing the engine must release its AdaptivePollScheduler; the scheduler is still alive")
        #expect(outcome.cancelled >= 1,
                "the released scheduler's in-flight sleep must be cancelled; cancelled=\(outcome.cancelled)")
        #expect(outcome.enteredAfterSettle == outcome.enteredAtRelease,
                "no poll iteration may begin after the engine is released; entered \(outcome.enteredAtRelease) then \(outcome.enteredAfterSettle)")
    }

    @Test("a disabled polling engine releases its scheduler and ends its poll loop, once released")
    func disabledPollingEngineEndsItsPollLoop() async throws {
        // Pins: disable() stops the loop, and releasing the engine afterwards leaves no
        // scheduler and no poll. This is the control: disable() is not part of the release fix.
        let outcome = try await releasePollingEngine(disableFirst: true)
        #expect(outcome.released,
                "disable() followed by release must leave no scheduler alive")
        #expect(outcome.cancelled >= 1,
                "disable() must cancel the in-flight sleep; cancelled=\(outcome.cancelled)")
        #expect(outcome.enteredAfterSettle == outcome.enteredAtRelease,
                "no poll iteration may begin after disable(); entered \(outcome.enteredAtRelease) then \(outcome.enteredAfterSettle)")
    }

    @Test("a started scheduler that is released ends its poll loop without stop()")
    func releasedSchedulerEndsItsLoop() async throws {
        // Pins: releasing the last reference to a started AdaptivePollScheduler deallocates
        // it, and the release cancels the sleep its loop is suspended in. No stop() is called.
        let sleeper = BlockingSchedulerSleeper()
        var owned: AdaptivePollScheduler? = AdaptivePollScheduler(
            pull: { .empty }, sleep: sleeper.sleep
        )
        await owned?.start()
        let started = try await pollUntilHeld { sleeper.entered >= 1 }
        try #require(started, "the poll loop must reach its first sleep")

        weak let scheduler: AdaptivePollScheduler? = owned
        owned = nil
        let released = try await pollUntilHeld { scheduler == nil }
        // The sleep's cancellation is counted on another executor. Wait for it, bounded, before
        // reading the count. A timeout leaves the count below one, which the assertion reports.
        _ = try await pollUntilHeld { sleeper.cancelled >= 1 }
        let cancelled = sleeper.cancelled
        // Stops a scheduler that survived the release, after its count is read. Nil when released.
        await scheduler?.stop()

        #expect(released,
                "releasing the last reference to a started scheduler must deallocate it")
        #expect(cancelled >= 1,
                "the released scheduler's in-flight sleep must be cancelled; cancelled=\(cancelled)")
    }
}
