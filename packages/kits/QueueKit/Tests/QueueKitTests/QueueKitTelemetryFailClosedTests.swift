// QueueKitTelemetryFailClosedTests.swift
//
// QueueKitTelemetry.reportQueueStats: a pendingCount read
// FAILURE must NOT be reported as `queue.depth = 0`. A fabricated zero is
// indistinguishable from a genuinely empty queue and would tell the observer
// "all drained" when the truth is "could not read the depth".
//
// FORCE-TEST: drive reportQueueStats with a QueueBackend whose pendingCount
// throws, capture the emitted StatSamples via RecentWindowSink, and assert:
//   - NO `queue.depth` metric is emitted (no fabricated floor).
//   - a `queue.depth_unavailable` metric sentinel IS emitted.
//   - the depth-derived `queue.idle_nonempty` metric is suppressed.
// Control: a backend whose pendingCount succeeds emits `queue.depth` and no
// `queue.depth_unavailable`.
//
// The suite also pins the 30 s emission throttle at the reportQueueStats level
// (see `reportQueueStatsHonoursEmissionInterval`).

import Testing
import Foundation
import SubstrateTypes
import IntellectusLib
@testable import QueueKit
import QueueKitSharedTestSupport

/// A QueueBackend stub whose `pendingCount()` either returns a fixed value or
/// throws `QueueError.backendUnavailable`, depending on `failPending`. All
/// other methods are inert — reportQueueStats only reads `pendingCount`.
private struct PendingFaultBackend: QueueBackend {
    let failPending: Bool
    let pending: Int

    func write(_ job: Job) async throws {}

    func drainAvailable(limit: Int) async throws -> [(job: Job, sessionID: SessionID)] { [] }

    func drainAvailable(stream: StreamID, limit: Int) async throws -> [(job: Job, sessionID: SessionID)] { [] }

    func pendingCount() async throws -> Int {
        if failPending {
            throw QueueError.backendUnavailable(detail: "forced pendingCount fault")
        }
        return pending
    }

    func watch(handler: @escaping @Sendable (Job, SessionID) async throws -> Void) async throws {}

    func complete(_ jobID: JobID, status: ObservationStatus, artifacts: [ArtifactRef]) async throws {}

    func inFlight() async throws -> [Job] { [] }

    func completed(streamID: StreamID?) async throws -> [Job] { [] }
}

// Tests in this suite mutate the Intellectus singleton (sink + enabled flag).
// .serialized prevents concurrent tests from racing on that shared global state.
@Suite("QueueKitTelemetry fail-closed depth (QUEUEKIT_SPEC § 6, telemetry depth accuracy)", .serialized)
struct QueueKitTelemetryFailClosedTests {

    /// Install a capturing sink, run reportQueueStats, return the emitted
    /// metric names. Restores the no-op sink + disabled gate afterward.
    /// The Intellectus facade is process-global and `.serialized` only
    /// orders THIS suite — concurrent suites also emit queue metrics while
    /// the spy is installed, so the capture is filtered to a per-call
    /// unique estate tag to pin the assertion to this run's emissions.
    private func capturedMetricNames(failPending: Bool) async -> [String] {
        let sink = RecentWindowSink(capacity: 64)
        Intellectus.install(sink: sink)
        Intellectus.setEnabled(true)
        defer {
            Intellectus.setEnabled(false)
            Intellectus.install(sink: NoOpSink.shared)
        }

        let estateTag = "test-estate-\(UUID().uuidString)"
        let window = QueueLatencyWindowBox(capacity: 16)
        let backend = PendingFaultBackend(failPending: failPending, pending: 3)
        await reportQueueStats(
            backend: backend,
            drained: [],            // nothing drained this cycle
            drainStart: 1000.0,
            now: 1000.5,
            estateTag: estateTag,
            window: window
        )

        return sink.snapshot().compactMap { sample in
            if case let .metric(name, _, tags, _) = sample,
               tags["estate"] == estateTag { return name }
            return nil
        }
    }

    @Test("pendingCount failure emits depth_unavailable, NOT a fabricated depth=0")
    func pendingFailureDoesNotFabricateZeroDepth() async {
        let names = await capturedMetricNames(failPending: true)
        #expect(
            !names.contains("queue.depth"),
            "a pendingCount fault must NOT emit queue.depth (a fabricated 0); got \(names)"
        )
        #expect(
            names.contains("queue.depth_unavailable"),
            "a pendingCount fault must emit queue.depth_unavailable; got \(names)"
        )
        #expect(
            !names.contains("queue.idle_nonempty"),
            "idle_nonempty cannot be computed without depth and must be suppressed; got \(names)"
        )
    }

    @Test("pendingCount success emits depth, NOT depth_unavailable (control)")
    func pendingSuccessEmitsDepth() async {
        let names = await capturedMetricNames(failPending: false)
        #expect(
            names.contains("queue.depth"),
            "a successful pendingCount must emit queue.depth; got \(names)"
        )
        #expect(
            !names.contains("queue.depth_unavailable"),
            "a successful read must NOT emit queue.depth_unavailable; got \(names)"
        )
    }

    /// When monitoring is disabled (Intellectus.isEnabled == false), reportQueueStats
    /// must return immediately — zero samples emitted, even when the throttle interval
    /// (now=99_999.0 >> lastEpoch=0.0) would otherwise allow emission.
    @Test("monitoring disabled — reportQueueStats emits zero samples")
    func monitoringDisabledEmitsNoSamples() async {
        let sink = RecentWindowSink(capacity: 64)
        Intellectus.install(sink: sink)
        Intellectus.setEnabled(false)
        defer {
            Intellectus.setEnabled(false)
            Intellectus.install(sink: NoOpSink.shared)
        }

        let window = QueueLatencyWindowBox(capacity: 16)
        let backend = PendingFaultBackend(failPending: false, pending: 3)
        // Use a far-future `now` so the throttle interval check would pass if
        // monitoring were enabled — confirming the gate fires before the throttle.
        await reportQueueStats(
            backend: backend,
            drained: [],
            drainStart: 0.0,
            now: 99_999.0,
            estateTag: "test-estate",
            window: window
        )

        let samples = sink.snapshot()
        #expect(
            samples.isEmpty,
            "monitoring disabled must produce zero samples; got \(samples.count)"
        )
    }

    // MARK: Emission throttle, through reportQueueStats

    // QueueKitTelemetryThrottleTests pin `QueueLatencyWindowBox.sample()`.
    // This test pins that `reportQueueStats` itself honours the 30 s gate:
    // ticks inside the interval emit nothing, the tick past it emits again.
    // It lives in this `.serialized` suite because it installs a sink and
    // enables the process-global Intellectus facade, as the tests above do;
    // a second suite doing the same would race them.
    @Test("reportQueueStats emits once per 30s interval, then again past it")
    func reportQueueStatsHonoursEmissionInterval() async {
        let sink = RecentWindowSink(capacity: 512)
        Intellectus.install(sink: sink)
        Intellectus.setEnabled(true)
        defer {
            Intellectus.setEnabled(false)
            Intellectus.install(sink: NoOpSink.shared)
        }

        let estateTag = "test-estate-\(UUID().uuidString)"
        let window = QueueLatencyWindowBox(capacity: 16)
        let backend = PendingFaultBackend(failPending: false, pending: 0)
        // t=1000 fires (last emission starts at 0); t=1001..1029.9 sit inside
        // the interval; t=1030.1 is 30.1 s past the first emission.
        for now in [1000.0, 1001.0, 1015.0, 1029.9, 1030.1] {
            await reportQueueStats(
                backend: backend,
                drained: [],
                drainStart: now,
                now: now,
                estateTag: estateTag,
                window: window
            )
        }

        // One `queue.drain_count` metric is reported per emission.
        let emissionTimes: [Double] = sink.snapshot().compactMap { sample in
            if case let .metric(name, _, tags, ts) = sample,
               name == "queue.drain_count",
               tags["estate"] == estateTag { return ts }
            return nil
        }
        #expect(
            emissionTimes == [1000.0, 1030.1],
            "only t=1000 and t=1030.1 may emit; got \(emissionTimes)"
        )
    }

    @Test("a drain the claim gate refused emits no drain telemetry; the next open pass does")
    func refusedDrainEmitsNoTelemetry() async throws {
        let sink = RecentWindowSink(capacity: 64)
        Intellectus.install(sink: sink)
        Intellectus.setEnabled(true)
        defer {
            Intellectus.setEnabled(false)
            Intellectus.install(sink: NoOpSink.shared)
        }
        let gate = StandInClaimGate(open: false)
        let kit = QueueKit(backend: try await makeInMemoryPersistenceKitBackend(claimGate: gate))
        kit.estateTag = "test-estate-\(UUID().uuidString)"
        try await kit.send(gateJob("j1", StreamID(rawValue: "encode"), 100))
        let drainCounts = {
            sink.snapshot().filter { sample in
                if case let .metric(name, _, tags, _) = sample {
                    return name == "queue.drain_count" && tags["estate"] == kit.estateTag
                }
                return false
            }.count
        }

        #expect(try await kit.drain(limit: 10).isEmpty)
        #expect(drainCounts() == 0)

        gate.setOpen(true)
        #expect(try await kit.drain(limit: 10).count == 1)
        #expect(drainCounts() == 1)
    }
}
