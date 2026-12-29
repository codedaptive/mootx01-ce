// QueueKitTelemetryThrottleTests.swift
//
// Verifies the 30-second emission throttle built into QueueLatencyWindowBox.
// The suite's tests are in QueueLatencyWindowBoxTests.swift.
//
// Contract tested:
//   1. N drain ticks within the interval: only the first call returns shouldEmit=true.
//   2. A call at t >= lastEmission + interval returns shouldEmit=true (second emission).
//   3. The latency window keeps accumulating on every tick regardless of shouldEmit.
//
// These tests exercise QueueLatencyWindowBox.sample() directly — no Intellectus
// global state needed, so these tests are safe for concurrent execution with
// other suites.

import Testing
import Foundation
@testable import QueueKit

@Suite("QueueLatencyWindowBox emission throttle")
struct QueueKitTelemetryThrottleTests {
}
