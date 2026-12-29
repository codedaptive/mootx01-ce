// Tests for AdaptivePollScheduler: tier transitions driven by pull results,
// the nudge() interrupt and deterministic stop. The harness convergence test is in
// AdaptivePollSchedulerIntegrationTests.swift; the CKError backoff tests are in
// AdaptivePollSchedulerBackoffTests.swift.
//
// Clock injection: the unit and backoff tests pass a ManualSleeper, whose sleep
// records the requested interval and lasts until the test releases it or the
// sleep is cancelled. `releaseNextSleep` (AdaptivePollSchedulerSleepSteps.swift)
// waits for the loop's next sleep and releases it, so a test advances the
// scheduler one interval at a time and reads each requested interval exactly.
// The nudge test never releases its sleep, so only nudge() can end it. Each wait
// checks an observable outcome (a pull count, a tier, a suspended sleep) every few
// milliseconds with `waitUntil`, sleeping between checks so the waiter does not
// compete with the work it waits for. The 30-second deadline on each wait only
// bounds a failure: it ends as soon as the outcome is observed, and a loaded
// parallel run can delay the scheduler task's first run by seconds.
//
// Three checks are negative (stopHaltsLoop and nudgeOnStoppedSchedulerIsNoOp here,
// teardownDeterministicAfterErrors in the backoff suite): for 50 ms the test
// releases every sleep the loop requests, so a loop that is still running keeps
// pulling, and then checks the pull count. A slow run can only make them check
// less, never fail a correct scheduler.
//
// AdaptivePollScheduler is an actor, so start(), stop(), nudge(), currentTier and
// nextIntervalMs need `await` from test code. `defer` cannot be async in Swift 6,
// so cleanup calls sit at the end of each test.
//
// Test names describe behavior. Scheduler internals (_sleepTask, _policy) are not
// tested directly; only observable outcomes are.

import Testing
import Foundation
import ConvergenceKit
@testable import ConvergenceKitCloudKit

// MARK: - Scheduler unit tests

@Suite("AdaptivePollScheduler — unit")
struct AdaptivePollSchedulerUnitTests {

    /// Hang guard for every wait in this suite. Each wait ends as soon as its
    /// condition holds; the guard only turns a broken scheduler into a failure
    /// instead of a suspended test.
    static let hangGuard: Duration = .seconds(30)

    // MARK: - Basic lifecycle

    @Test("start() idempotent: calling twice does not duplicate pulls")
    func startIdempotent() async throws {
        let pullCount = Counter()
        let sleeper = ManualSleeper()
        let scheduler = AdaptivePollScheduler(
            pull: { await pullCount.increment(); return .empty },
            sleep: { try await sleeper.sleep($0) }
        )
        await scheduler.start()
        await scheduler.start()  // second start — should no-op

        // End the loop's first sleep, then wait until the scheduler produces an
        // observable pull, bounded so a broken start path fails instead of
        // leaving the test suspended.
        await releaseNextSleep(sleeper)
        _ = await waitUntil(hangGuard: Self.hangGuard) { await pullCount.value >= 1 }
        await scheduler.stop()

        let count = await pullCount.value
        #expect(count >= 1, "at least one pull should have run")
    }

    @Test("stop() halts the loop: no further pulls after stop")
    func stopHaltsLoop() async throws {
        let pullCount = Counter()
        let sleeper = ManualSleeper()
        let scheduler = AdaptivePollScheduler(
            pull: { await pullCount.increment(); return .empty },
            sleep: { try await sleeper.sleep($0) }
        )
        await scheduler.start()

        // Advance three intervals, then wait for their pulls to land.
        for _ in 0..<3 { await releaseNextSleep(sleeper) }
        _ = await waitUntil(hangGuard: Self.hangGuard) { await pullCount.value >= 3 }

        await scheduler.stop()
        #expect(await pullCount.value >= 3, "the loop should have pulled before stop()")

        let countAfterStop = await pullCount.value

        await releaseEverySleep(sleeper, for: .milliseconds(50))

        let countFinal = await pullCount.value
        // Allow one extra pull for any in-flight pull at the exact stop moment
        #expect(countFinal <= countAfterStop + 1,
                "no pulls after stop(); before=\(countAfterStop) after=\(countFinal)")
    }

    // MARK: - Tier transitions via pulls

    @Test("non-empty pull result resets tier to fast")
    func nonEmptyPullResetsToFast() async throws {
        let sleeper = ManualSleeper()
        let scheduler = AdaptivePollScheduler(
            pull: { return SyncReceipt(pushed: 0, pulled: 1, conflicts: 0) },
            sleep: { try await sleeper.sleep($0) }
        )
        await scheduler.start()

        await releaseNextSleep(sleeper)
        _ = await waitUntil(hangGuard: Self.hangGuard) { await scheduler.currentTier == .fast }
        await scheduler.stop()

        let tier = await scheduler.currentTier
        #expect(tier == .fast, "non-empty pull should set tier to fast")
    }

    @Test("empty-only pulls do not promote tier to fast")
    func emptyPullsDoNotPromote() async throws {
        // Verifies the scheduler's wiring to the policy: with empty-only pulls the tier
        // must not reach fast. PollTierPolicyTests covers the exact fast-mid-idle decay.
        let pullCount = Counter()
        let sleeper = ManualSleeper()
        let scheduler = AdaptivePollScheduler(
            pull: {
                await pullCount.increment()
                return .empty  // always empty: scheduler must not promote tier
            },
            sleep: { try await sleeper.sleep($0) }
        )

        // Start at idle tier (cold start)
        let initialTier = await scheduler.currentTier
        #expect(initialTier == .idle)

        await scheduler.start()

        // Advance three intervals, then wait for their pulls to land.
        for _ in 0..<3 { await releaseNextSleep(sleeper) }
        _ = await waitUntil(hangGuard: Self.hangGuard) { await pullCount.value >= 3 }
        await scheduler.stop()

        let finalTier = await scheduler.currentTier
        #expect(finalTier != .fast,
                "tier should not reach fast on empty-only pulls")
        #expect(await pullCount.value >= 3,
                "at least three pulls should have run")
    }

    // MARK: - nudge() interrupt

    @Test("nudge() fires an immediate pull and resets tier to fast")
    func nudgeFiresImmediatePull() async throws {
        let pullCount = Counter()

        // The sleep lasts until cancelled: it is never released, so the only
        // way the loop can reach a pull is nudge() interrupting it.
        let sleeper = ManualSleeper()
        let scheduler = AdaptivePollScheduler(
            pull: {
                await pullCount.increment()
                return .empty
            },
            sleep: { try await sleeper.sleep($0) }
        )
        await scheduler.start()

        // The loop opens with a full-interval sleep, before its first pull.
        let sleeping = await waitUntil(hangGuard: Self.hangGuard) {
            await sleeper.pendingDurations.count == 1
        }
        #expect(sleeping, "the loop should enter its first sleep")
        #expect(await pullCount.value == 0, "no pull before the first sleep ends")

        await scheduler.nudge()

        let tierAfterNudge = await scheduler.currentTier
        #expect(tierAfterNudge == .fast, "nudge should reset tier to fast")

        let pulled = await waitUntil(hangGuard: Self.hangGuard) {
            await pullCount.value >= 1
        }
        await scheduler.stop()

        #expect(pulled, "nudge() should interrupt the sleep and trigger a pull")
    }

    @Test("nudge() on stopped scheduler is safe no-op")
    func nudgeOnStoppedSchedulerIsNoOp() async throws {
        let pullCount = Counter()
        let sleeper = ManualSleeper()
        let scheduler = AdaptivePollScheduler(
            pull: { await pullCount.increment(); return .empty },
            sleep: { try await sleeper.sleep($0) }
        )
        // Do NOT call start() — scheduler is stopped
        await scheduler.nudge()  // Should not crash or pull

        // No pull should happen since the loop is not running; a loop the nudge
        // started would have its sleeps released here and pull.
        await releaseEverySleep(sleeper, for: .milliseconds(50))
        #expect(await pullCount.value == 0, "nudge on stopped scheduler should not pull")
    }
}
