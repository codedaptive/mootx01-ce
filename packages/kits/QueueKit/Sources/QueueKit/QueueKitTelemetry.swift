// QueueKitTelemetry.swift
// Kept whole past 150 lines: reportQueueStats is one function, under the queue.* metric list.
//
// Self-report telemetry for QueueKit — emits queue depth, throughput,
// latency, and backpressure metrics via IntellectusLib.
//
// Off when monitoring is disabled (single atomic bool, ~1 ns). On-path:
// one pendingCount() query + a few Intellectus.report calls.
// Never modifies queue state; purely additive side effects.
//
// Metric namespace: queue.*
//   queue.depth              — pending job count at snapshot time
//   queue.depth_unavailable  — 1 when the pending-count read failed (no queue.depth that cycle)
//   queue.drain_count        — jobs claimed in the last drain call
//   queue.idle_nonempty      — 1.0 when depth>0 but drain returned 0
//   queue.latency_p50_ms     — median drain latency (ms) over recent window
//   queue.latency_p95_ms     — 95th-pct drain latency (ms) over recent window
//   queue.head_of_line_age_s — age of oldest drained job (seconds), or 0.0 when work is pending but drain returned no jobs
//
// Tags: estate (estate UUID string), kit ("QueueKit")

import Foundation
import IntellectusLib

// MARK: - Report entry point

// Minimum seconds between queue.* metric emissions per QueueKit instance (one
// throttle shared by every stream the instance drains).
//
// A busy queue drains 100+ times per second; without rate-limiting every
// drain tick emits up to six metrics (depth or depth_unavailable, drain_count,
// idle_nonempty, p50, p95, head_of_line_age_s),
// flooding the metric_samples table. 30 s keeps the dashboard responsive
// without producing millions of rows per day.
//
// The latency window ACCUMULATES on every tick regardless (see
// QueueLatencyWindowBox.sample); emission carries the aggregate over the
// whole window, not just the last tick.
private let EMISSION_INTERVAL_S: Double = 30.0

/// Emit queue-state metrics after a drain call completes.
///
/// Off-path cost is a single `Atomic<Bool>` load + branch when monitoring
/// is disabled — effectively zero overhead. When enabled, samples the
/// latency window every tick but rate-limits all Intellectus.report calls
/// to at most once per `EMISSION_INTERVAL_S` (30 s) per `window` (one per
/// QueueKit instance, shared by every stream it drains), preventing a metric flood.
///
/// - Parameters:
///   - backend:    The QueueBackend whose pending count to read.
///   - drained:    The jobs returned by the last drain() call.
///   - drainStart: Epoch-seconds when the drain call started.
///   - now:        Epoch-seconds at drain completion (caller-supplied).
///   - estateTag:  The estate UUID string for metric tagging.
///   - window:     The running latency window (thread-safe box maintained by
///     the caller; see `QueueLatencyWindowBox` for why it must be guarded).
public func reportQueueStats(
    backend: any QueueBackend,
    drained: [(job: Job, sessionID: SessionID)],
    drainStart: Double,
    now: Double,
    estateTag: String,
    window: QueueLatencyWindowBox
) async {
    // Off-path gate: single atomic load + branch. ~1 ns when disabled.
    guard Intellectus.isEnabled else { return }

    let drainLatencyMs = (now - drainStart) * 1000.0

    // Sample the window on every drain tick (window accumulates between
    // emissions). Check the throttle gate atomically inside the box.
    let (p50, p95, shouldEmit) = window.sample(drainLatencyMs, now: now, interval: EMISSION_INTERVAL_S)

    // Rate-limit: skip emission until the interval elapses.
    guard shouldEmit else { return }

    // All Intellectus.report calls below fire at most once per EMISSION_INTERVAL_S.
    let tags: [String: String] = ["estate": estateTag, "kit": "QueueKit"]

    // Snapshot depth at this emission point. A pendingCount read failure must
    // NOT be reported as `queue.depth = 0`: a fabricated zero is
    // indistinguishable from a genuinely empty queue and would tell the
    // observer "all drained" when the truth is "could not read the depth".
    // On failure we emit NO depth metric (the consumer sees a gap, not a false
    // floor) and a dedicated `queue.depth_unavailable` error counter so the
    // read fault is itself observable. When depth is unknown, idle_nonempty and
    // the 0.0 head-of-line sentinel are skipped; head_of_line_age_s from the
    // drained jobs is still emitted, since it does not depend on the depth.
    let depthOpt = try? await backend.pendingCount()
    if let depth = depthOpt {
        Intellectus.report(.metric(
            name: "queue.depth",
            value: Double(depth),
            tags: tags,
            ts: now
        ))
    } else {
        Intellectus.report(.metric(
            name: "queue.depth_unavailable",
            value: 1,
            tags: tags,
            ts: now
        ))
    }

    // Jobs returned by this drain call.
    Intellectus.report(.metric(
        name: "queue.drain_count",
        value: Double(drained.count),
        tags: tags,
        ts: now
    ))

    // idle_nonempty = 1 when there are pending jobs but drain returned 0.
    // Non-zero signals the drain is falling behind: queue growing faster
    // than it is being consumed. Skipped entirely when depth is unknown —
    // emitting 0 (or 1) from an unread depth would fabricate a falling-behind
    // verdict the read could not support.
    if let depth = depthOpt {
        let idleNonempty: Double = (depth > 0 && drained.isEmpty) ? 1.0 : 0.0
        Intellectus.report(.metric(
            name: "queue.idle_nonempty",
            value: idleNonempty,
            tags: tags,
            ts: now
        ))
    }

    // Latency percentiles from the rolling window — already computed above.
    // Both values reflect ALL drain ticks since the last emission, not just
    // the current tick (the window accumulates every call to sample()).
    Intellectus.report(.metric(
        name: "queue.latency_p50_ms",
        value: p50,
        tags: tags,
        ts: now
    ))
    Intellectus.report(.metric(
        name: "queue.latency_p95_ms",
        value: p95,
        tags: tags,
        ts: now
    ))

    // Head-of-line age. When drain returned nothing despite a non-empty queue
    // the age is unknown, so a 0.0 sentinel is emitted. When drain returned
    // jobs, use the oldest drained job's submit time as a proxy for pipeline
    // latency.
    // HLC physicalTime is milliseconds since epoch.
    // The depth>0-and-idle branch is only honest when depth is known; if depth
    // could not be read, fall through to the drained-jobs proxy (or nothing).
    if let depth = depthOpt, depth > 0, drained.isEmpty {
        // Pending jobs present but none drained; age unknown without reading
        // job records — emit 0 as the "blocked, unknown age" sentinel.
        Intellectus.report(.metric(
            name: "queue.head_of_line_age_s",
            value: 0.0,
            tags: tags,
            ts: now
        ))
    } else if let oldest = drained.min(by: { $0.job.submittedAt < $1.job.submittedAt }) {
        // Age = current epoch seconds - job's submit epoch seconds.
        // HLC.physicalTime is ms since epoch; convert to seconds.
        let submitEpochS = Double(oldest.job.submittedAt.physicalTime) / 1000.0
        let ageS = max(0, now - submitEpochS)
        Intellectus.report(.metric(
            name: "queue.head_of_line_age_s",
            value: ageS,
            tags: tags,
            ts: now
        ))
    }
}
