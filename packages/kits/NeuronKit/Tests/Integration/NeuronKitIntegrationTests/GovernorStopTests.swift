// GovernorStopTests.swift
//
// Tests for the AutonomicGovernor stop path.
//
// A host stops an estate's governor with `requestStop()` (one-way, non-blocking)
// or `stop()` (requests the stop, then waits for run() to return and for every
// duty Task tick() spawned to finish). These tests pin the contract:
//   1. stopEndsRunLoop: the inter-tick sleep wakes at once; run() returns well
//      inside the 60 s base tick.
//   2. stopLeavesNoWorkerRunning: no duty Task survives stop().
//   3. secondStopIsNoOp: a second stop() returns at once and changes nothing.
//   4. stopLetsRunningDutyFinish: a duty already running when stop() arrives
//      runs to completion; it is joined, never cancelled.
//   5. stopBeforeRunReturnsImmediately: stop() with no run in progress returns
//      at once, and a later run() returns without starting a loop.
//   6. no new duty starts once a stop is requested, at the governor's tick.
//
// The governor runs over FakeGovernorSubstrate, so no estate is opened.
// Tests that reach a tick hold the shared Intellectus lock until stop() joins
// their duties, as committed; over the fake no duty reaches an emitter. The
// pre-stopped run reaches no emitter and holds no lock.

import Foundation
import Synchronization
import Testing
@testable import NeuronKit

/// Counts what the injected graph-analytics duty did. Actor-isolated so the
/// duty Task and the test can share it without a data race.
private actor GovernorStopDutyProbe {
    private(set) var started = 0
    private(set) var completed = 0
    private(set) var sawCancellation = 0

    func begin() { started += 1 }
    func finish(cancelled: Bool) {
        completed += 1
        if cancelled { sawCancellation += 1 }
    }
}

/// Lets a duty handler reach the governor it runs under. The handler is built
/// before the governor exists, so the governor is stored here afterwards.
final class GovernorStopRequester: Sendable {
    private let governor = Mutex<AutonomicGovernor?>(nil)

    func set(_ governor: AutonomicGovernor) {
        self.governor.withLock { $0 = governor }
    }

    /// Calls `requestStop()` on the stored governor, if one has been set.
    func requestStop() {
        governor.withLock { $0?.requestStop() }
    }

    /// Drops the stored governor, breaking the handler-to-governor reference.
    func clear() {
        governor.withLock { $0 = nil }
    }
}

@Suite("AutonomicGovernor stop and join", .serialized)
struct GovernorStopTests {

    // MARK: - Infrastructure

    /// Builds a governor over a fresh FakeGovernorSubstrate with a
    /// test-controlled graph-analytics handler. Int.max suppresses repeat
    /// producer duties, not their first fire; the pool paths are nil, so pool
    /// reduce is suppressed. When `requester` is given, the handler calls
    /// `requestStop()` on the governor after it starts.
    private func makeGovernor(
        baseTickMs: Int,
        handlerDelayMs: UInt64,
        probe: GovernorStopDutyProbe,
        requester: GovernorStopRequester? = nil
    ) -> AutonomicGovernor {
        FakeGovernorSubstrate().makeGovernor(
            baseTickMs: baseTickMs,
            graphAnalyticsIntervalMs: 0,           // fire on every tick
            graphAnalytics: { _ in
                await probe.begin()
                requester?.requestStop()
                do {
                    try await Task.sleep(nanoseconds: handlerDelayMs * 1_000_000)
                    await probe.finish(cancelled: Task.isCancelled)
                } catch {
                    await probe.finish(cancelled: true)
                }
            })
    }

    /// Waits until the probe has started at least `count` duties. The caller
    /// requires the result before calling stop(), so a missing duty fails the
    /// test instead of passing it silently.
    private func waitForStarted(_ probe: GovernorStopDutyProbe, count: Int) async -> Bool {
        await waitUntil { await probe.started >= count }
    }

    // MARK: 1. stop wakes the inter-tick sleep

    @Test("stop ends the run loop well inside the 60 s base tick")
    func stopEndsRunLoop() async throws {
        try await withSharedIntellectusLock {
            let probe = GovernorStopDutyProbe()
            let gov = makeGovernor(baseTickMs: 60_000, handlerDelayMs: 0, probe: probe)
            let runTask = Task { await gov.run() }
            do {
                let armed = await waitForStarted(probe, count: 1)
                try #require(armed)
            } catch {
                await gov.stop()
                await runTask.value
                throw error
            }

            let clock = ContinuousClock()
            let t0 = clock.now
            await gov.stop()
            await runTask.value
            let elapsed = clock.now - t0

            #expect(elapsed < .seconds(2),
                "run() must return promptly on stop, not after the 60 s sleep; took \(elapsed)")
            #expect(gov.isStopRequested == true)
        }
    }

    // MARK: 2. no duty survives stop

    @Test("stop leaves no duty Task running")
    func stopLeavesNoWorkerRunning() async throws {
        try await withSharedIntellectusLock {
            let probe = GovernorStopDutyProbe()
            let gov = makeGovernor(baseTickMs: 60_000, handlerDelayMs: 300, probe: probe)
            let runTask = Task { await gov.run() }
            do {
                let armed = await waitForStarted(probe, count: 1)
                try #require(armed)
            } catch {
                await gov.stop()
                await runTask.value
                throw error
            }

            await gov.stop()
            await runTask.value

            #expect(await gov.inFlightDutyCount == 0,
                "every duty tick() spawned must be joined before stop() returns")
            let started = await probe.started
            let completed = await probe.completed
            #expect(started >= 1)
            #expect(completed == started,
                "every started duty must have finished by the time stop() returns")
        }
    }

    // MARK: 3. second stop is a no-op

    @Test("a second stop returns at once and leaves the governor stopped")
    func secondStopIsNoOp() async throws {
        try await withSharedIntellectusLock {
            let probe = GovernorStopDutyProbe()
            let gov = makeGovernor(baseTickMs: 60_000, handlerDelayMs: 0, probe: probe)
            let runTask = Task { await gov.run() }
            do {
                let armed = await waitForStarted(probe, count: 1)
                try #require(armed)
            } catch {
                await gov.stop()
                await runTask.value
                throw error
            }

            await gov.stop()
            await runTask.value

            let clock = ContinuousClock()
            let t0 = clock.now
            await gov.stop()
            let elapsed = clock.now - t0

            #expect(elapsed < .milliseconds(500),
                "second stop() must return at once; took \(elapsed)")
            #expect(gov.isStopRequested == true)
            #expect(await gov.inFlightDutyCount == 0)
        }
    }

    // MARK: 4. a running duty is allowed to finish

    @Test("a duty in progress when stop arrives runs to completion, not cancelled")
    func stopLetsRunningDutyFinish() async throws {
        try await withSharedIntellectusLock {
            let probe = GovernorStopDutyProbe()
            let gov = makeGovernor(baseTickMs: 60_000, handlerDelayMs: 300, probe: probe)
            let runTask = Task { await gov.run() }
            do {
                let armed = await waitForStarted(probe, count: 1)
                try #require(armed)
            } catch {
                await gov.stop()
                await runTask.value
                throw error
            }

            // The handler is still sleeping (300 ms) when stop arrives.
            await gov.stop()
            await runTask.value

            #expect(await probe.completed >= 1, "the in-progress duty must finish")
            #expect(await probe.sawCancellation == 0,
                "stop must not cancel a duty that is already running")
        }
    }

    // MARK: 5. stop before run

    @Test("stop with no run in progress returns at once; a later run returns without looping")
    func stopBeforeRunReturnsImmediately() async throws {
        let probe = GovernorStopDutyProbe()
        let gov = makeGovernor(baseTickMs: 60_000, handlerDelayMs: 0, probe: probe)

        let clock = ContinuousClock()
        let t0 = clock.now
        await gov.stop()
        let stopElapsed = clock.now - t0
        #expect(stopElapsed < .seconds(1),
            "stop() with no run in progress must not wait; took \(stopElapsed)")

        let t1 = clock.now
        await gov.run()
        let runElapsed = clock.now - t1
        #expect(runElapsed < .seconds(2),
            "run() after stop must return at once; took \(runElapsed)")

        #expect(gov.isStopRequested == true)
        #expect(await probe.started == 0, "a stopped governor must start no duty")
        #expect(await gov.inFlightDutyCount == 0)
    }

    // MARK: 6. no new duty after a stop request

    @Test("a stop requested from inside a duty stops the next tick from spawning")
    func stopFromDutyBlocksNextTick() async throws {
        try await withSharedIntellectusLock {
            let probe = GovernorStopDutyProbe()
            let requester = GovernorStopRequester()
            let gov = makeGovernor(
                baseTickMs: 60_000, handlerDelayMs: 0, probe: probe, requester: requester)
            requester.set(gov)

            let now = Date()
            do {
                // The first tick spawns the analytics duty, which requests the stop.
                _ = await gov.tick(now: now)
                let ran = await waitUntil { await probe.completed >= 1 }
                try #require(ran)
                #expect(gov.isStopRequested == true)

                let before = await probe.started
                // A direct tick after the stop must not spawn the duty again.
                _ = await gov.tick(now: now.addingTimeInterval(1))
                try await Task.sleep(nanoseconds: 200_000_000)

                #expect(await probe.started == before,
                    "tick() after a stop request must not start a new duty")
                #expect(await gov.inFlightDutyCount == 0)
            } catch {
                await gov.stop()
                throw error
            }

            await gov.stop()
            requester.clear()
        }
    }
}
