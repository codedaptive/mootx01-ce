import Testing
import Foundation
import IntellectusLib
import Synchronization
@testable import AriaMCP
@testable import AriaResident

/// Tests for server-metrics telemetry wiring.
///
/// `globalRPCCounter` coverage: the counter is an Atomic<Int> and increments
/// correctly (the HTTP serve path drives the same increment path). The
/// `reportServerMetrics` tests drive the Intellectus gate and live in the
/// integration target's ServerMetricsTelemetryIntegrationTests.swift.
@Suite("ServerMetricsTelemetry", .serialized)
struct ServerMetricsTelemetryTests {

    // MARK: - globalRPCCounter

    @Test("globalRPCCounter: add increments the counter atomically")
    func globalRPCCounterIncrements() {
        // Snapshot before so the test is insensitive to the process-global counter
        // state from prior test runs or real HTTP activity.
        let before = globalRPCCounter.load(ordering: .relaxed)
        globalRPCCounter.add(1, ordering: .relaxed)
        globalRPCCounter.add(1, ordering: .relaxed)
        let after = globalRPCCounter.load(ordering: .relaxed)
        #expect(after == before + 2)
    }
}
