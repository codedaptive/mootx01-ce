// OutboxDrainDebouncer.swift
//
// Coalescing scheduler that debounces outbox drain triggers.
//
// PROBLEM: naive push-on-every-write creates per-keystroke push storms.
// A user typing in a text field fires a write per character; without
// coalescing, each character would attempt a push to CloudKit or a
// federation relay, wasting bandwidth and hitting rate limits (B-11).
//
// SOLUTION: arm() starts or extends a coalescing window. The trigger
// fires once the write stream quiets (coalescingWindow elapses with no
// new arm()). A max-latency ceiling guarantees a trigger even under a
// hot write stream: the trigger fires within maxLatency of the burst's
// first arm(), whatever writes follow.
//
// DESIGN:
// - Pure scheduler: no CloudKit, no PersistenceKit, no observer coupling.
//   All dependencies injected (sleep primitive, trigger closure) so the
//   type is deterministically unit-testable with a fake clock.
// - Single owned Task per burst; no fire-and-forget tasks. Task handle
//   is stored in `task` and cancelled explicitly by arm() or cancel().
// - Generation counter prevents double-trigger when a completing sleep
//   races a new arm() or cancel(). Actor isolation serializes all access;
//   generation is the final guard against a stale fireTrigger() call.
// - cancel() is async: awaits the owned Task so callers get a
//   deterministic teardown guarantee. After cancel() returns, the
//   trigger will NOT be called — the I-2 contract.
//
// CONSTANTS (OutboxDrainDebouncer.Constants):
//   coalescingWindow = 2 s  — window reset by each arm()
//   maxLatency       = 10 s — ceiling from the burst's first arm()
//
// USAGE (CloudKitStateActor):
//   enable()  → creates a debouncer whose trigger calls push()
//   disable() → awaits debouncer.cancel() before clearing state
//   recordOutbound() → calls debouncer.arm() after successful append
//
// Used by CloudKitStateActor (ConvergenceKitCloudKit). Any backend that
// owns a durable outbox can adopt the same pattern.
//
// arm() and fireTrigger are in OutboxDrainDebouncer+Arm.swift; cancel() is
// in OutboxDrainDebouncer+Cancel.swift.

import Foundation

// MARK: - OutboxDrainDebouncer

/// Coalescing scheduler that fires a trigger after write activity quiets.
///
/// Call `arm()` after each durable outbox write. `arm()` starts or extends
/// a coalescing window; if another `arm()` arrives before the window expires,
/// the window resets from the current time. The trigger fires once the window
/// expires without a new arm() call.
///
/// The max-latency ceiling guarantees forward progress: even a sustained write
/// stream fires the trigger within `maxLatency` of the burst's first `arm()`.
///
/// All methods are actor-isolated. Callers from other actors use `await`.
/// The actor's executor ensures no concurrent mutation of generation, task,
/// or firstArmTime.
public actor OutboxDrainDebouncer {

    // MARK: - Constants

    /// Time constants for the coalescing window and max-latency ceiling.
    public enum Constants {
        /// Coalescing window: each arm() resets this countdown before triggering.
        ///
        /// WHY 2 s: coalesces rapid-fire writes (e.g. a batch of 10 upserts in a
        /// tight loop) into one push while keeping perceived latency short for
        /// interactive single-row edits. A single isolated write triggers a push
        /// within 2 s of the edit.
        public static let coalescingWindow: Duration = .seconds(2)

        /// Max-latency ceiling: the trigger fires within this time of the first
        /// arm() in a burst, even if writes never stop.
        ///
        /// WHY 10 s: a sustained write stream (bulk import, large migration) must
        /// not defer push indefinitely. Without the ceiling, arm() resetting the
        /// window on every write would postpone the trigger until writes stop.
        /// 10 s balances batch efficiency against sync responsiveness.
        public static let maxLatency: Duration = .seconds(10)
    }

    // MARK: - Dependencies (injected)

    /// Sleep primitive. Production: `{ try await Task.sleep(for: $0) }`.
    ///
    /// Tests inject a fake that records requested durations and completes
    /// them on demand — no wall time, fully deterministic. The injected
    /// sleep must throw CancellationError when the Task is cancelled so
    /// the debouncer's cancel path works correctly.
    let sleepFn: @Sendable (Duration) async throws -> Void

    /// Trigger closure. Typically the engine's push() wrapped with error handling.
    ///
    /// Called exactly once per burst, after the coalescing window expires or
    /// the max-latency ceiling is hit. Must be @Sendable because the actor stores
    /// it and calls it from its own executor.
    let triggerFn: @Sendable () async -> Void

    // MARK: - Configuration

    let coalescingWindow: Duration
    let maxLatency: Duration

    // MARK: - Internal state

    /// Generation counter. Incremented on every arm() and on cancel().
    ///
    /// fireTrigger(generation:) is a no-op unless its token matches the
    /// current generation. This prevents double-trigger when arm() is called
    /// while the previous task's sleep is completing: the previous task's
    /// fireTrigger call arrives on the actor's executor AFTER arm() has
    /// advanced generation, so the stale token fails the guard check and the
    /// trigger is not called twice.
    var generation: UInt64 = 0

    /// The active debounce task. Never fire-and-forget: this reference is
    /// always stored here until the task is replaced (by arm()) or cancelled
    /// (by cancel()). cancel() awaits task.value before returning.
    var task: Task<Void, Never>?

    /// When the current burst started (the instant of the first arm() that
    /// created the active task). Nil when no burst is in progress.
    ///
    /// Ceiling enforcement: sleep duration is bounded to
    ///   min(now + coalescingWindow, firstArmTime + maxLatency) - now
    /// so the trigger fires within maxLatency of the burst start even if
    /// arm() keeps extending the window.
    var firstArmTime: ContinuousClock.Instant?

    // MARK: - Init

    public init(
        coalescingWindow: Duration = Constants.coalescingWindow,
        maxLatency: Duration = Constants.maxLatency,
        sleep: @escaping @Sendable (Duration) async throws -> Void,
        trigger: @escaping @Sendable () async -> Void
    ) {
        self.coalescingWindow = coalescingWindow
        self.maxLatency = maxLatency
        self.sleepFn = sleep
        self.triggerFn = trigger
    }
}
