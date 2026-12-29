// QueueLatencyWindow.swift
//
// The rolling drain-latency window behind queue.latency_p50_ms and _p95_ms.

import Foundation

// MARK: - Latency window

/// A rolling window of drain-latency samples for percentile computation.
/// Maintained by the QueueKit caller across drain calls.
///
/// The struct itself is NOT synchronised — concurrent access goes through
/// `QueueLatencyWindowBox`.
public struct QueueLatencyWindow: Sendable {
    private var samples: [Double] = []
    private let capacity: Int

    public init(capacity: Int = 100) { self.capacity = capacity }

    public mutating func append(_ ms: Double) {
        samples.append(ms)
        if samples.count > capacity { samples.removeFirst() }
    }

    /// Returns the p-th percentile of the current window (0–100).
    /// Returns 0 when the window is empty or `p` is out of range / non-finite.
    ///
    /// A non-finite or out-of-range `p` would compute an index outside the
    /// sorted window, and `Int(_:)` traps on NaN or infinity, so the guard runs first.
    public func percentile(_ p: Double) -> Double {
        guard p.isFinite, p >= 0, p <= 100 else { return 0 }
        guard !samples.isEmpty else { return 0 }
        let sorted = samples.sorted()
        let idx = Int((p / 100.0) * Double(sorted.count - 1))
        return sorted[max(0, min(idx, sorted.count - 1))]
    }
}
