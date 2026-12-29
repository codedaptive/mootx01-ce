// recordLatencyNs.swift

import Synchronization

/// Record the latency of one completed request (nanoseconds) into the
/// cumulative total and the appropriate fast/mid/slow bucket.
/// Atomic.add return values are discarded — we only need the side-effect.
@inline(__always)
func recordLatencyNs(_ ns: Int) {
    _ = globalLatencyNsTotal.add(ns, ordering: .relaxed)
    switch ns {
    case ..<1_000_000:        _ = globalLatencyBucketFast.add(1, ordering: .relaxed)
    case ..<50_000_000:       _ = globalLatencyBucketMid.add(1, ordering: .relaxed)
    default:                  _ = globalLatencyBucketSlow.add(1, ordering: .relaxed)
    }
}
