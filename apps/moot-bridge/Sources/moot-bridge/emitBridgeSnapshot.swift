import IntellectusLib

/// Emits a bridge-stats snapshot's per-backend series + secondary-failure count
/// into the stats store via IntellectusLib, so moot-mgr can dashboard a live bridge
/// session. IntellectusLib drops the samples while its gate is off; the bridge calls this
/// only with the stats store open, when the gate is on.
/// Returns the number of samples handed to IntellectusLib, so the caller can count them.
@discardableResult
func emitBridgeSnapshot(_ snap: BridgeStatsSnapshot, now: Double) -> Int {
    for s in snap.series {
        // The series label (e.g. "mempalace.tools/call", "mootx01.tools/call.mirror")
        // becomes a tag so the dashboard can split the two backends and the
        // primary vs. mirror paths.
        Intellectus.report(.metric(name: "bridge.latency_ms.mean",
                                   value: s.mean * 1000, tags: ["series": s.label], ts: now))
        Intellectus.report(.metric(name: "bridge.latency_ms.p95",
                                   value: s.p95 * 1000, tags: ["series": s.label], ts: now))
        Intellectus.report(.metric(name: "bridge.count",
                                   value: Double(s.totalCount), tags: ["series": s.label], ts: now))
    }
    Intellectus.report(.metric(name: "bridge.secondary_failures",
                               value: Double(snap.secondaryFailureCount), tags: [:], ts: now))
    // Three samples per series, then the secondary-failure sample.
    return snap.series.count * 3 + 1
}
