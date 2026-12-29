import Foundation
import IntellectusLib

// MARK: - Drawer query telemetry

/// Emit a drawer-query (read) metric.
///
/// Called at the end of `DrawerStore.drawersIn` / `allDrawers` and similar
/// bulk-read methods, after the result array is populated.
///
/// `locuskit.drawer.query_latency_ms`: wall time for the query.
/// `locuskit.drawer.query_result_count`: number of drawers returned.
///
/// Tags: `estate`, `query` — `query` is a short label (e.g. "wing",
/// "wing_room", "all") so per-query-path latency is queryable.
///
/// - Parameters:
///   - start: Epoch seconds when the query method was entered.
///   - end: Epoch seconds at the operation boundary, for duration only.
///   - resultCount: Number of drawers returned by the query.
///   - estateTag: The estate UUID string.
///   - queryLabel: Short label for the query path (e.g. "wing", "all").
@inline(__always)
func emitDrawerQuery(start: Double, end: Double, resultCount: Int,
                     estateTag: String, queryLabel: String) {
    // Latency: wall time from entry to result-ready, independent of ts.
    // Keep each timestamp read inside report's enabled-only autoclosure (S-93).
    Intellectus.report(.metric(
        name: "locuskit.drawer.query_latency_ms",
        value: (end - start) * 1000.0,
        tags: ["estate": estateTag, "query": queryLabel],
        ts: Date().timeIntervalSince1970
    ))
    // Result count: drawers returned; useful for detecting empty-wing
    // and large-corpus conditions.
    Intellectus.report(.metric(
        name: "locuskit.drawer.query_result_count",
        value: Double(resultCount),
        tags: ["estate": estateTag, "query": queryLabel],
        ts: Date().timeIntervalSince1970
    ))
}
