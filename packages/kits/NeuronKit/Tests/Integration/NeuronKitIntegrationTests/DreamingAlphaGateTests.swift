// DreamingAlphaGateTests.swift — REM-ALPHA pending-count gate tests
// The ALPHA gate requires both a due timer and a non-empty dreaming queue.
//
// The §12.2 gate skips the dreaming cycle when the dreaming queue is empty
// (or not yet mounted), EVEN when the timer interval is due. Only a non-empty
// queue proceeds to the full dreaming-daemon pump + drain path.
//
// Coverage:
//   §1  POSITIVE: dreaming queue has pending items AND timer due
//                 → governor tick FIRES the dreaming cycle (dreamingFired=true).
//   §2  NEGATIVE: dreaming queue EMPTY AND timer due
//                 → governor tick does NOT fire (dreamingFired=false).
//                 Anti-regression: this test MUST fail if the gate is removed.
//   §3  CADENCE:  dreaming queue has pending items BUT timer interval not
//                 elapsed → governor tick does NOT fire (dreamingFired=false).
//
// The governor runs over FakeGovernorSubstrate, so no estate is opened. The
// fake dreaming queue stands in for the estate's: one external-origin recall
// over two co-surfaced drawers enqueues one DreamingItem, so each such recall
// is one `enqueue()`. The queue starts unmounted (nil), and the dreaming
// cycle's drain empties it to 0, as the estate's drain does.

import Foundation
import Testing
@testable import NeuronKit

@Suite("T9 REM-ALPHA Pending-Count Gate — AutonomicGovernor §12.2")
struct DreamingAlphaGateTests {

    // MARK: - Infrastructure

    /// Build a governor optimised for deterministic tick() tests:
    /// - every cadence other than dreaming's is Int.max (first tick only);
    /// - no graph-analytics or topology handler and no pool paths, so those
    ///   duties do no work;
    /// - tick() uses its own `now` parameter, not the clock.
    ///
    /// A fired ALPHA cycle emits `neuronkit.dream.cycle`; each test therefore
    /// holds the shared Intellectus lock and joins the duties with `gov.stop()`
    /// before the lock is released (see IntellectusTestLock.swift).
    private func makeGovernor(_ fake: FakeGovernorSubstrate) -> AutonomicGovernor {
        fake.makeGovernor(baseTickMs: 5_000)
    }

    // MARK: - §1 POSITIVE: pending items + timer due → dreaming fires

    /// Verify that the governor fires the dreaming cycle when:
    ///   (a) the dreaming queue has pending items (one item enqueued), AND
    ///   (b) the first-tick timer is due.
    ///
    /// The pending-count gate sees count > 0, the timer gate is due →
    /// both pass → dreaming pump runs.
    @Test("§1: pending > 0 AND timer due → dreamingFired = true")
    func positiveQueuePendingAndTimerDueFires() async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorSubstrate()

            // One external-origin recall → one DreamingItem in the queue.
            await fake.queue.enqueue()

            // Confirm the pending count before ticking.
            let pending = await fake.queue.pending
            #expect(pending != nil && pending! >= 1,
                "setup: expected ≥ 1 pending dreaming item, got \(pending as Any)")

            let gov = makeGovernor(fake)

            // First-tick-fires behaviour: last_timer_fire is nil → timer due.
            // Pending gate: Some(1) > 0 → proceed.
            let t31 = Date(timeIntervalSince1970: 31)
            let report = await gov.tick(now: t31)

            #expect(report.dreamingFired,
                "§1 POSITIVE: pending > 0 + timer due → dreamingFired must be true")

            // Join the duties this governor spawned inside the lock, so no emit
            // outlives it.
            await gov.stop()
        }
    }

    // MARK: - §2 NEGATIVE: empty queue + timer due → dreaming does NOT fire

    /// Verify that the governor does NOT fire the dreaming cycle when the
    /// dreaming queue is empty (or not mounted), even when the timer is due.
    ///
    /// This is the anti-regression: without the §12.2 pending-count gate, the
    /// governor would call dreaming.pump() here and do wasteful work.
    /// The test MUST FAIL if the gate is removed.
    @Test("§2: empty queue (nil) + timer due → dreamingFired = false (anti-regression)")
    func negativeEmptyQueueTimerDueNoFire() async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorSubstrate()

            // No external-origin recall: the dreaming queue is never mounted,
            // so pending returns nil.
            let pending = await fake.queue.pending
            #expect(pending == nil,
                "setup: expected dreaming queue not mounted (nil), got \(pending as Any)")

            let gov = makeGovernor(fake)

            // Tick at t = 31 s — timer is DUE (first-tick-fires: no prior fire).
            // Pending gate: nil → skip. dreaming must NOT fire.
            let t31 = Date(timeIntervalSince1970: 31)
            let report = await gov.tick(now: t31)

            #expect(!report.dreamingFired,
                "§2 NEGATIVE: empty queue (nil) + timer due → dreamingFired must be false")

            // Join the duties this governor spawned inside the lock, so no emit
            // outlives it.
            await gov.stop()
        }
    }

    @Test("§2b: timer boundary and drained queue", arguments: [
        TimerBoundaryCase(elapsed: 299, enqueue: true, fires: false),
        TimerBoundaryCase(elapsed: 299.5, enqueue: true, fires: false),
        TimerBoundaryCase(elapsed: 300, enqueue: true, fires: true),
        TimerBoundaryCase(elapsed: 300, enqueue: false, fires: false),
    ])
    func timerBoundaryAndDrainedQueue(row: TimerBoundaryCase) async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorSubstrate()
            await fake.queue.enqueue()
            let gov = makeGovernor(fake)
            let base = Date(timeIntervalSince1970: 1_800_000_000)
            let first = await gov.tick(now: base)
            #expect(first.dreamingFired)
            #expect(await gov.dreamingTriggerMode() == .timer)
            #expect(await fake.queue.pending == 0)

            if row.enqueue {
                await fake.queue.enqueue()
            }
            #expect(await fake.queue.pending == (row.enqueue ? 1 : 0))
            let second = await gov.tick(now: base.addingTimeInterval(row.elapsed))
            #expect(second.dreamingFired == row.fires)
            await gov.stop()
        }
    }

    // MARK: - §3 CADENCE: timer-mode cadence gate + NK-2 event-mode pumpOnEvent wiring

    /// Verify the cadence gate and NK-2 event-mode wiring together.
    ///
    /// After the first dreaming cycle fires at t=0, the SolverBandit updates the
    /// trigger mode based on the cycle's reward. If the bandit selects .timer mode,
    /// the timer gate holds at t=10 s (10 s < 300 s interval, timer not due →
    /// dreamingFired = false). If the bandit selects .event or .hybrid mode, the
    /// NK-2 pumpOnEvent path fires at t=10 s (pending > 0, threshold = 1 →
    /// dreamingFired = true) — this is CORRECT NK-2 behavior: event-mode estates
    /// receive near-realtime cycles as observations accumulate, independent of the
    /// timer cadence.
    ///
    /// The test reads `gov.dreamingTriggerMode()` after the first tick to determine
    /// which assertion applies. Both paths are validated.
    @Test("§3: cadence gate (timer mode) + NK-2 event-mode pumpOnEvent wiring")
    func cadenceTimerNotDueAndEventModeWiring() async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorSubstrate()

            // Enqueue one item and fire the first tick to set the timer baseline.
            // The first tick fires dreaming (nil last fire → always fires) and drains.
            await fake.queue.enqueue()
            let gov = makeGovernor(fake)

            let t0 = Date(timeIntervalSince1970: 0)
            do {
                let first = await gov.tick(now: t0)
                // The first tick fires dreaming (first-tick-fires) and drains the queue.
                // Timer baseline is now set at t=0. The bandit may update trigger mode.
                let _ = first.dreamingFired

                // Read the bandit-selected trigger mode AFTER the first cycle.
                let modeAfterFirstCycle = await gov.dreamingTriggerMode()

                // Enqueue a NEW item AFTER the first tick drained the queue.
                await fake.queue.enqueue()

                let pending = await fake.queue.pending
                #expect(pending != nil && pending! >= 1,
                    "§3 setup: expected ≥ 1 pending item after second enqueue, got \(pending as Any)")

                // Tick at t=10 s: timer baseline was set at t=0; elapsed = 10 s < 300 s.
                let t10 = Date(timeIntervalSince1970: 10)
                let report = await gov.tick(now: t10)

                switch modeAfterFirstCycle {
                case .timer:
                    // Timer mode: timer NOT due (10 s < 300 s), pumpOnEvent returns nil →
                    // dreamingFired must be false. This is the classic cadence gate.
                    #expect(!report.dreamingFired,
                        "§3 CADENCE (timer mode): pending > 0 but timer not due → dreamingFired must be false")
                case .event, .hybrid:
                    // Event / hybrid mode: pumpOnEvent fires when pending ≥ threshold (1).
                    // Timer NOT due only blocks the timer path, not the event path.
                    // This is correct NK-2 behavior: near-realtime dreaming for event estates.
                    #expect(report.dreamingFired,
                        "§3 NK-2 (event/hybrid mode): pending > 0 → pumpOnEvent must fire → dreamingFired = true")
                }
            } catch {
                await gov.stop()
                throw error
            }

            // Join the duties this governor spawned inside the lock, so no emit
            // outlives it.
            await gov.stop()
        }
    }
}
