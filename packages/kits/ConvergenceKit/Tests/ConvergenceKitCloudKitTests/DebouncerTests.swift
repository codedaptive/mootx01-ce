// DebouncerTests.swift
//
// Tests for OutboxDrainDebouncer.
//
// Unit tests (DebouncerTests suite):
//   - coalescing: two arm() calls within the window produce exactly one trigger
//   - ceiling: repeated arm(now:) calls at injected clock values fire within maxLatency
//   - backoff re-arm: the trigger closure can call arm() to re-queue after failure
//   - teardown race: arm() then cancel() → no trigger after cancel() returns
//
// The integration tests (AutoPushOnWriteTests suite) are in AutoPushOnWriteTests.swift.
//
// Timing strategy:
//   Unit tests inject a ManualSleeper (ManualSleeper.swift): every sleep the
//   debouncer requests suspends until the test releases it, and throws
//   CancellationError when the debouncer cancels its task. A loaded parallel
//   test run cannot make a trigger "late". Waits check an observable condition
//   every few milliseconds (waitUntil); their deadline is only a hang guard.
//   arm(now:) with explicit ContinuousClock.Instant values drives the ceiling
//   math, and the test reads back the durations requested.
//
//   One assertion waits a fixed span: the generation-guard test gives a stale
//   trigger 200 ms to appear. It is a negative check, so a slow run can only
//   make it check less, never fail a correct debouncer.

import Testing
import Foundation
@testable import ConvergenceKit

// MARK: - TriggerCounter

/// Actor-isolated counter for tracking trigger invocations across async boundaries.
/// Captured by @Sendable closures passed to OutboxDrainDebouncer.trigger.
private actor TriggerCounter {
    private(set) var count: Int = 0
    func increment() { count += 1 }
}

// MARK: - DebouncerTests

@Suite("OutboxDrainDebouncer — coalescing and teardown")
struct DebouncerTests {

    // MARK: - Coalescing

    /// Two arm() calls within the coalescing window must fire exactly one trigger.
    ///
    /// The second arm() cancels the first task, so only the second task's sleep
    /// is still suspended when the test releases it; the first sleep threw.
    /// The generation guard against a first sleep that completes anyway is
    /// covered by `staleSleepCompletionDoesNotTrigger`.
    @Test("coalescing: two arm() calls within the window produce exactly one trigger")
    func coalescingProducesOneTrigger() async throws {
        let counter = TriggerCounter()
        let sleeper = ManualSleeper()
        let debouncer = OutboxDrainDebouncer(
            coalescingWindow: .milliseconds(5),
            maxLatency: .milliseconds(50),
            sleep: { try await sleeper.sleep($0) },
            trigger: { await counter.increment() }
        )

        await debouncer.arm()
        await debouncer.arm()

        // Both tasks have asked to sleep and the first has been cancelled.
        let settled = await waitUntil {
            let requested = await sleeper.requested.count
            let live = await sleeper.pendingDurations.count
            return requested == 2 && live == 1
        }
        #expect(settled, "coalescing: one live sleep expected after the second arm()")
        #expect(await counter.count == 0, "coalescing: no trigger before the window elapses")
        #expect(await sleeper.requested == [.milliseconds(5), .milliseconds(5)])

        await sleeper.releaseAll()
        let fired = await waitUntil { await counter.count >= 1 }
        #expect(fired, "coalescing: trigger should fire once the window elapses")

        // Nothing is left to fire: the first task was cancelled and its sleep threw.
        await debouncer.cancel()
        let finalCount = await counter.count
        #expect(finalCount == 1,
                "coalescing: exactly 1 trigger expected; got \(finalCount)")
    }

    // MARK: - Generation guard

    /// A cancelled task whose sleep completes anyway must not trigger.
    ///
    /// The sleeper ignores cancellation, so the first task's sleep stays
    /// suspended after the second arm() cancels it, and releasing it lets that
    /// task reach fireTrigger() with a stale generation. Only the generation
    /// guard keeps it from firing a second trigger.
    @Test("generation guard: a cancelled task whose sleep completes does not trigger")
    func staleSleepCompletionDoesNotTrigger() async throws {
        let counter = TriggerCounter()
        let sleeper = ManualSleeper(ignoresCancellation: true)
        let debouncer = OutboxDrainDebouncer(
            coalescingWindow: .milliseconds(5),
            maxLatency: .milliseconds(50),
            sleep: { try await sleeper.sleep($0) },
            trigger: { await counter.increment() }
        )

        await debouncer.arm()
        await debouncer.arm()

        // Both sleeps are suspended: the cancelled one did not throw.
        let bothSuspended = await waitUntil {
            await sleeper.pendingDurations.count == 2
        }
        #expect(bothSuspended, "generation guard: both sleeps should be suspended")

        await sleeper.releaseAll()
        let fired = await waitUntil { await counter.count >= 1 }
        #expect(fired, "generation guard: the current task should trigger")

        // Negative check: give the stale task time to fire a second trigger.
        let second = await waitUntil(hangGuard: .milliseconds(200)) {
            await counter.count >= 2
        }
        #expect(!second, "generation guard: the stale task must not trigger")
        await debouncer.cancel()
        #expect(await counter.count == 1)
    }

    // MARK: - Ceiling

    /// Repeated arm(now:) calls at injected clock values must bound the sleep by
    /// the ceiling (`firstArmTime + maxLatency`), even though the coalescing
    /// window exceeds maxLatency.
    ///
    /// coalescingWindow = 50 ms (large so the ceiling always dominates).
    /// maxLatency       = 20 ms.
    ///
    /// Clock injection scenario:
    ///   arm(now: t0+0):  sleep = min(50, 20) = 20 ms
    ///   arm(now: t0+5):  sleep = min(55, 15) = 15 ms
    ///   arm(now: t0+10): sleep = min(60, 10) = 10 ms
    ///   arm(now: t0+16): sleep = min(66,  4) =  4 ms  ← ceiling dominates
    ///
    /// Only the last sleep (4 ms) is still suspended; releasing it fires one trigger.
    @Test("ceiling: injected clock values drive ceiling math; trigger fires within maxLatency")
    func ceilingBoundsLatency() async throws {
        let counter = TriggerCounter()
        let sleeper = ManualSleeper()
        let debouncer = OutboxDrainDebouncer(
            coalescingWindow: .milliseconds(50), // deliberately large so ceiling wins
            maxLatency: .milliseconds(20),
            sleep: { try await sleeper.sleep($0) },
            trigger: { await counter.increment() }
        )

        let t0 = ContinuousClock.now
        // Advance the injected clock to simulate a hot write stream.
        // Each arm cancels the previous task and recalculates the sleep duration;
        // the ceiling shrinks the sleep as the burst ages.
        await debouncer.arm(now: t0)                                  // sleep=20ms
        await debouncer.arm(now: t0.advanced(by: .milliseconds(5)))   // sleep=15ms
        await debouncer.arm(now: t0.advanced(by: .milliseconds(10)))  // sleep=10ms
        await debouncer.arm(now: t0.advanced(by: .milliseconds(16)))  // sleep=4ms (ceiling wins)

        let settled = await waitUntil {
            let requested = await sleeper.requested.count
            let live = await sleeper.pendingDurations.count
            return requested == 4 && live == 1
        }
        #expect(settled, "ceiling: one live sleep expected after the fourth arm()")
        // The four tasks may reach the sleeper in any order; compare as a set.
        #expect(Set(await sleeper.requested) ==
                [.milliseconds(20), .milliseconds(15), .milliseconds(10), .milliseconds(4)])
        #expect(await sleeper.pendingDurations == [.milliseconds(4)],
                "ceiling: the live sleep must end at firstArmTime + maxLatency")

        await sleeper.releaseAll()
        let fired = await waitUntil { await counter.count >= 1 }
        #expect(fired, "ceiling: trigger should fire when the last sleep ends")
        await debouncer.cancel()
        let ceilingCount = await counter.count
        #expect(ceilingCount == 1, "ceiling: expected exactly 1 trigger")
    }

    // MARK: - Backoff re-arm

    /// The trigger closure must be able to call arm() to re-queue a push attempt.
    ///
    /// This models the transport-failure backoff path in CloudKitStateActor.enable():
    /// on SyncError.transportFailure the trigger re-arms the debouncer so the next
    /// attempt is made after a short coalescing window rather than immediately.
    ///
    /// The test verifies:
    ///   1. First trigger fires (count == 1), re-arms debouncer.
    ///   2. Second trigger fires from the re-arm (count == 2).
    ///   3. Second trigger does NOT re-arm; no third sleep is requested.
    @Test("backoff re-arm: trigger can call arm() to queue a retry push")
    func backoffReArmFromTrigger() async throws {
        let counter = TriggerCounter()
        let sleeper = ManualSleeper()
        // Box breaks the reference cycle: trigger closure → debouncer → trigger closure.
        final class Box: @unchecked Sendable { var value: OutboxDrainDebouncer? }
        let box = Box()

        let debouncer = OutboxDrainDebouncer(
            coalescingWindow: .milliseconds(5),
            maxLatency: .milliseconds(50),
            sleep: { try await sleeper.sleep($0) },
            trigger: { [box] in
                let c = await counter.count
                await counter.increment()
                if c == 0 {
                    // First trigger: simulate re-arm on transport failure.
                    await box.value?.arm()
                }
                // Second trigger: no re-arm — stop the chain.
            }
        )
        box.value = debouncer

        await debouncer.arm()

        #expect(await waitUntil { await sleeper.pendingDurations.count == 1 })
        await sleeper.releaseAll()

        // The first trigger re-arms: a second sleep is requested.
        let rearmed = await waitUntil {
            let fired = await counter.count
            let live = await sleeper.pendingDurations.count
            return fired == 1 && live == 1
        }
        #expect(rearmed, "backoff re-arm: the first trigger should re-arm the debouncer")
        await sleeper.releaseAll()

        let bothFired = await waitUntil { await counter.count >= 2 }
        #expect(bothFired, "backoff re-arm: second trigger should fire")
        await debouncer.cancel()
        let rearmCount = await counter.count
        #expect(rearmCount == 2, "backoff re-arm: expected exactly 2 triggers")
        #expect(await sleeper.requested.count == 2,
                "backoff re-arm: the second trigger must not re-arm")
    }

    // MARK: - Teardown race

    /// arm() followed immediately by cancel() must NOT fire the trigger.
    ///
    /// Three-layer guarantee (documented in OutboxDrainDebouncer):
    ///   1. generation &+= 1 in cancel() invalidates any queued fireTrigger().
    ///   2. task?.cancel() makes the suspended sleep throw CancellationError.
    ///   3. await t?.value waits for the task to complete; after cancel() returns,
    ///      the trigger is provably silent — fireTrigger() either never ran (sleep
    ///      threw) or ran but found a stale generation token and returned immediately.
    ///
    /// This is the I-2 contract: after disable() returns, no push can fire.
    /// The CloudKitStateActor.disable() method relies on this guarantee when it
    /// calls `await drainDebouncer?.cancel()` before clearing engine state.
    @Test("teardown race: arm() then cancel() — no trigger after cancel() returns")
    func teardownRaceNoTriggerAfterCancel() async throws {
        let counter = TriggerCounter()
        let sleeper = ManualSleeper()
        let debouncer = OutboxDrainDebouncer(
            coalescingWindow: .milliseconds(5),
            maxLatency: .milliseconds(50),
            sleep: { try await sleeper.sleep($0) },
            trigger: { await counter.increment() }
        )

        await debouncer.arm()
        #expect(await waitUntil { await sleeper.pendingDurations.count == 1 })

        // cancel() awaits the task, so when it returns the task has ended. It
        // runs in a child task under the hang guard: if cancel() stopped
        // cancelling the sleep, it would wait forever on the suspended sleep.
        let returned = TriggerCounter()
        let canceller = Task {
            await debouncer.cancel()
            await returned.increment()
        }
        let cancelReturned = await waitUntil { await returned.count == 1 }
        #expect(cancelReturned, "teardown race: cancel() must end the sleeping task")

        // Releasing afterwards must not wake anything: the sleep already threw.
        // On the failure path it also lets the hung cancel() finish.
        await sleeper.releaseAll()
        await canceller.value

        let teardownCount = await counter.count
        #expect(teardownCount == 0,
                "teardown race: trigger must not fire after cancel() returns (I-2 contract)")
        #expect(await sleeper.pendingDurations.isEmpty,
                "teardown race: no sleep may be left suspended after cancel()")
    }
}
