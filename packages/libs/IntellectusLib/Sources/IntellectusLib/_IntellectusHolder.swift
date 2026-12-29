// _IntellectusHolder.swift
//
// The internal state holder behind the `Intellectus` facade: installed sink
// and enabled flag.
//
// Threading model:
//   - `_IntellectusHolder` is a final class marked `@unchecked Sendable`.
//   - `_enabled` is a `Synchronization.Atomic<Bool>`. Reads are lock-free
//     (single atomic load). Writes use `.releasing` ordering; reads use
//     `.acquiring` ordering to establish a happens-before edge between
//     `setEnabled(true)` and the subsequent `isEnabled` reads.
//   - `_sink` is NSLock-protected. The lock is acquired only to snapshot
//     the sink reference (an `any StatsSink` existential): a brief critical
//     section during install and during the on-path snapshot. The sink's
//     `receive` runs outside the lock (SPEC I-7).
//   - The OFF-path (`report(_:)` when disabled) touches ONLY the atomic gate:
//     a single `Atomic<Bool>.load(.acquiring)` + branch. No lock. No
//     `@autoclosure` evaluation. No allocation.
//
// Off-path cost: one Atomic<Bool> load(.acquiring) + branch (lock-free).
// On-path cost: atomic load + NSLock acquire (brief) + sink snapshot + NSLock
//   release + autoclosure evaluation + receive(). Contention on the write path
//   (install/setEnabled) is rare by design.
//
// Why Synchronization.Atomic and not NSLock for the enabled flag:
//   An uncontended NSLock acquire and release costs more than one atomic
//   load, and the enabled gate is the hot path.
//   The platform floor is macOS 27 / iOS 27, which makes Synchronization
//   available unconditionally. The sink still uses NSLock because `any
//   StatsSink` is not atomically swappable — it requires a mutual-exclusion
//   section during install to prevent a torn existential read.

import Foundation
import Synchronization

// MARK: - _IntellectusHolder (internal)

/// Internal state holder for the global telemetry system.
///
/// Not exposed publicly. Callers use the `Intellectus` enum facade.
final class _IntellectusHolder: @unchecked Sendable {

    // Lock-free enabled gate using Synchronization.Atomic<Bool>.
    // Default false (monitoring off).
    //
    // Load ordering: .acquiring — pairs with the .releasing store in
    // setEnabled(_:) to establish a happens-before edge. Any state
    // written before setEnabled(true) is visible after isEnabled returns
    // true.
    //
    // Atomic<Bool> is ~Copyable (move-only); storing it as a `let`
    // property of this final class is safe — the class is the unique owner.
    private let _enabled: Atomic<Bool> = Atomic(false)

    // NSLock serialises reads and writes to _sink only. Acquisition is
    // on the on-path only (when monitoring is enabled). The off-path
    // (disabled) never acquires this lock — it returns after the atomic
    // load above.
    private let _sinkLock = NSLock()

    // The currently-installed sink. Starts as the no-op default.
    // Replaced by install(sink:). Holding it as `any StatsSink`
    // allows any conforming concrete type.
    private var _sink: any StatsSink = NoOpSink.shared

    // MARK: - Host API (rare, write path)

    /// Install a new sink. Thread-safe. The previous sink is replaced
    /// atomically from the perspective of callers.
    ///
    /// Installation is expected to be rare (once at startup). It holds
    /// the sink lock briefly; in-flight `report(_:)` calls on other threads
    /// will either use the old sink or the new one — never both.
    func install(sink: any StatsSink) {
        _sinkLock.lock()
        _sink = sink
        _sinkLock.unlock()
    }

    /// Enable or disable the telemetry gate.
    ///
    /// When `enabled` is `false` (the default), `report(_:)` is a
    /// no-op and the payload autoclosure is never evaluated. Set to
    /// `true` only when an observer is ready to consume samples.
    ///
    /// Uses `.releasing` store ordering so subsequent `isEnabled` reads
    /// (`.acquiring`) correctly observe the update.
    func setEnabled(_ enabled: Bool) {
        _enabled.store(enabled, ordering: .releasing)
    }

    /// Current enabled state. Lock-free atomic load.
    ///
    /// Uses `.acquiring` load ordering to pair with the `.releasing` store
    /// in `setEnabled`. Establishes a happens-before edge so any state
    /// written before `setEnabled(true)` is visible after this returns true.
    var isEnabled: Bool {
        _enabled.load(ordering: .acquiring)
    }

    // MARK: - Emission (hot path)

    /// Emit a sample if monitoring is enabled.
    ///
    /// The `make` autoclosure is evaluated **only** when enabled is `true`.
    /// When disabled, this function returns after a single `Atomic<Bool>`
    /// load + branch with no allocation, no lock, and no payload build.
    ///
    /// The OFF-path touches only `_enabled` (the atomic). The sink lock is
    /// never acquired on the off-path.
    ///
    /// - Parameter make: Autoclosure that constructs the `StatSample`.
    ///                   Not evaluated when monitoring is disabled.
    @inline(__always)
    func report(_ make: @autoclosure () -> StatSample) {
        // OFF-path gate: single atomic load. No lock, no allocation.
        // If disabled, the autoclosure argument is never evaluated.
        guard _enabled.load(ordering: .acquiring) else { return }

        // ON-path: snapshot the sink under the lock so a concurrent
        // install() cannot change the existential between our check and
        // our call.
        _sinkLock.lock()
        let sink = _sink
        _sinkLock.unlock()

        // Evaluate the payload OUTSIDE the lock. The autoclosure runs
        // only when enabled. The sink receives the sample unlocked —
        // the sink is Sendable and handles its own internal synchronisation.
        sink.receive(make())
    }
}
