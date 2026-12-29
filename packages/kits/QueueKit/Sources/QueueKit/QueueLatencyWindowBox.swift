// QueueLatencyWindowBox.swift
//
// The lock-guarded latency window and emission throttle one QueueKit shares across drains.

import Foundation
import Synchronization

/// Thread-safe holder for the rolling drain-latency window.
///
/// Concurrent drainers on one `QueueKit` instance are LEGITIMATE — the
/// encode worker and the discrete import worker share the per-estate
/// queue, and each `drain(stream:)` call reports into the same window.
/// An unguarded `var` window under that concurrency corrupts the sample
/// array's heap buffer.
///
/// Combined inner state — latency window AND emission throttle — guarded
/// by a single Mutex so sample-and-check-throttle is one atomic operation.
/// This prevents a concurrent drain from racing between "shouldEmit=true"
/// and the subsequent emission gate update.
public final class QueueLatencyWindowBox: Sendable {
    /// Inner state: mutable under the Mutex lock.
    private struct Inner {
        var window: QueueLatencyWindow
        /// Epoch-seconds of the last Intellectus.report emission for this
        /// QueueKit instance (every stream it drains). Starts at 0.0, so the
        /// first call emits exactly when the caller-supplied `now` is at least
        /// `interval` (30 s at the call site). Any real epoch clock passes;
        /// a test clock that starts below the interval does not.
        var lastEmissionEpoch: Double = 0.0
    }

    private let inner: Mutex<Inner>

    public init(capacity: Int = 100) {
        inner = Mutex(Inner(window: QueueLatencyWindow(capacity: capacity)))
    }

    /// Append a latency sample, then check the emission throttle.
    ///
    /// The sample is ALWAYS appended so the rolling window accumulates every
    /// drain tick — the aggregate p50/p95 reflects all ticks, not just the
    /// ones that fire an emission.
    ///
    /// - Parameters:
    ///   - ms: Drain latency in milliseconds.
    ///   - now: Current epoch-seconds (caller-supplied; never calls Date()).
    ///   - interval: Minimum seconds between emissions (pass 30.0 from the
    ///               `EMISSION_INTERVAL_S` constant at the call site).
    /// - Returns: `(p50, p95, shouldEmit)` — percentiles from the current
    ///            window plus a flag that is `true` at most once per `interval`.
    ///            When `shouldEmit` is `true`, `lastEmissionEpoch` is updated
    ///            to `now` inside the lock.
    public func sample(_ ms: Double, now: Double, interval: Double) -> (p50: Double, p95: Double, shouldEmit: Bool) {
        inner.withLock { state in
            state.window.append(ms)
            let p50 = state.window.percentile(50)
            let p95 = state.window.percentile(95)
            let shouldEmit = now - state.lastEmissionEpoch >= interval
            if shouldEmit { state.lastEmissionEpoch = now }
            return (p50, p95, shouldEmit)
        }
    }
}
