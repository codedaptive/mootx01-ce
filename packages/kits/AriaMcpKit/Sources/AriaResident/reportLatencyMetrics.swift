// reportLatencyMetrics.swift

import IntellectusLib

/// Emit `server.latency_ns_total` and the three latency bucket counts,
/// stamped `now`. Called by `reportServerMetrics` after its monitoring gate.
func reportLatencyMetrics(
    latencyNsTotal: Int,
    latencyFast: Int,
    latencyMid: Int,
    latencySlow: Int,
    now: Double
) {
    Intellectus.report(.metric(
        name: "server.latency_ns_total",
        value: Double(latencyNsTotal),
        tags: ["kit": "AriaResident"],
        ts: now
    ))

    // Latency bucket counters provide a coarse p50/p95 proxy without a
    // full histogram: p95 is in the mid bucket when fast is under 95% of
    // the total and slow is 5% or less; when slow is over 5%, the tail is
    // visible.
    Intellectus.report(.metric(
        name: "server.latency_fast_count",
        value: Double(latencyFast),
        tags: ["kit": "AriaResident"],
        ts: now
    ))
    Intellectus.report(.metric(
        name: "server.latency_mid_count",
        value: Double(latencyMid),
        tags: ["kit": "AriaResident"],
        ts: now
    ))
    Intellectus.report(.metric(
        name: "server.latency_slow_count",
        value: Double(latencySlow),
        tags: ["kit": "AriaResident"],
        ts: now
    ))
}
