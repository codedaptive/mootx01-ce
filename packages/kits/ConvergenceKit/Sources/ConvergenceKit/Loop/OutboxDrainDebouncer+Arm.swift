// OutboxDrainDebouncer+Arm.swift
//
// arm() and the generation-checked trigger its task fires.

import Foundation

extension OutboxDrainDebouncer {

    // MARK: - arm()

    /// Arm the debouncer after a write. Starts or extends the coalescing window.
    ///
    /// If no task is running, records `firstArmTime` (burst start) and launches
    /// a task that sleeps for `min(coalescingWindow, remaining ceiling)`.
    ///
    /// If a task is already running, cancels it and relaunches with recalculated
    /// sleep duration. The window resets from `now`; the ceiling stays fixed at
    /// `firstArmTime + maxLatency`. As the burst ages, the ceiling dominates and
    /// the sleep shortens, ensuring the trigger fires within maxLatency.
    ///
    /// - Parameter now: The logical current time. Default is `ContinuousClock.now`.
    ///   Tests pass an explicit value to control timing without wall-clock dependency.
    public func arm(now: ContinuousClock.Instant = ContinuousClock.now) {
        // Record burst start the first time this burst is armed.
        let first = firstArmTime ?? now
        if firstArmTime == nil { firstArmTime = now }

        // Cancel the stale task. The new one replaces it below.
        task?.cancel()

        // Advance generation so any queued fireTrigger() from the cancelled
        // task is a no-op. Actor isolation guarantees the cancelled task's
        // fireTrigger() call must wait for arm() to release the executor
        // before running — by then self.generation != myGen.
        generation &+= 1
        let myGen = generation

        // Compute sleep duration.
        //
        // windowDeadline  = now + coalescingWindow  (extended on each arm())
        // ceilingDeadline = first + maxLatency      (fixed for this burst)
        // sleepUntil      = min(window, ceiling)    (ceiling wins as burst ages)
        // sleepDuration   = max(0, sleepUntil - now)  (never negative)
        let windowDeadline  = now + coalescingWindow
        let ceilingDeadline = first + maxLatency
        let sleepUntil      = min(windowDeadline, ceilingDeadline)
        let sleepDuration   = max(.zero, sleepUntil - now)

        // Capture sleepFn by value (it is @Sendable). The sleep is awaited, so it
        // does not hold the actor's executor: the actor stays responsive to new
        // arm() and cancel() calls while the task sleeps.
        let capturedSleep = sleepFn
        task = Task { [weak self] in
            do {
                try await capturedSleep(sleepDuration)
            } catch {
                // CancellationError (arm() restarted or cancel() called) or
                // fake-clock error: do not trigger.
                return
            }
            // Hop to the actor's executor for the generation check and trigger.
            await self?.fireTrigger(generation: myGen)
        }
    }

    // MARK: - fireTrigger (private)

    /// Invoke the trigger if this generation is still current.
    ///
    /// Called on the actor's executor after the task's sleep completes.
    /// The generation check is the final guard against stale invocations.
    private func fireTrigger(generation: UInt64) async {
        guard generation == self.generation else {
            // Stale: arm() or cancel() advanced self.generation since this
            // task's sleep started. Drop without triggering.
            return
        }
        // Clear burst state BEFORE calling the trigger. This allows the
        // trigger closure to re-arm the debouncer (e.g. on transport failure)
        // without the re-arm seeing an active task already in the slot.
        task = nil
        firstArmTime = nil
        await triggerFn()
    }
}
