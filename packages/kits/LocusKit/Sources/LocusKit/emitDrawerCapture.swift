import Foundation
import IntellectusLib

// MARK: - Drawer telemetry

/// Emit drawer-capture latency and count metrics.
///
/// Called after a successful capture in `captureDrawer(_:now:)`,
/// `consolidateTransactionally`, or `foldInTransactionally`. The caller supplies
/// clock readings in seconds as `start` and `end` to measure duration only:
/// `captureDrawer` uses monotonic uptime; consolidation and fold-in use `Date`
/// epoch seconds. Both metrics use the verb's threaded `now` in epoch seconds
/// as `ts` (I-6, S-85), matching Rust.
///
/// `locuskit.drawer.capture_latency_ms`: elapsed time from method entry to
/// operation boundary (includes gate validation + storage write).
/// `locuskit.drawer.capture_count`: increment-by-1 counter for each
/// successful capture event.
///
/// Tags: `estate` — the estate UUID string identifying the estate.
///
/// - Parameters:
///   - start: Clock reading in seconds before the operation, for duration only.
///   - end: Reading from the same clock after the operation, for duration only.
///   - ts: The verb's threaded `now` in epoch seconds (I-6, S-85).
///   - estateTag: The estate UUID string.
@inline(__always)
func emitDrawerCapture(start: Double, end: Double, ts: Double, estateTag: String) {
    // Latency: elapsed seconds from the caller's clock, converted to milliseconds.
    // Provides per-estate drawer ingest cost for dashboard funnel.
    Intellectus.report(.metric(
        name: "locuskit.drawer.capture_latency_ms",
        value: (end - start) * 1000.0,
        tags: ["estate": estateTag],
        ts: ts
    ))
    // Count: one unit per successful capture.
    // Separate counter so the Activity view can show total ingested drawers
    // per estate without needing to aggregate the latency histogram.
    Intellectus.report(.metric(
        name: "locuskit.drawer.capture_count",
        value: 1.0,
        tags: ["estate": estateTag],
        ts: ts
    ))
}
