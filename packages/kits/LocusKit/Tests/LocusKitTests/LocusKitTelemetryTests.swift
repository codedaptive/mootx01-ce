// LocusKitTelemetryTests.swift
//
// Tests for LocusKit self-report telemetry.
//
// §1 Disabled gate: with monitoring OFF, no metric is emitted and
//    functional results are unchanged.
// §2 Drawer capture emissions: addDrawer emits capture_latency_ms and
//    capture_count when monitoring is ON.
// §3 Drawer query emissions: drawersIn and allDrawers emit query metrics
//    when monitoring is ON.
// §4 KGFact emissions: addKGFact emits add_count; kgFacts and allKGFacts
//    emit query_result_count.
// §5 Tunnel emissions: addTunnel emits tunnel.add_count.
// §6 Conformance: functional results are identical with monitoring ON and OFF.
// §7 Verb-layer event emissions: Estate.capture(CaptureFrame/TunnelCaptureFrame)
//    and Estate.captureBatch emit StatSample.event with kind=.capture, correct
//    nounType, rowID, and estate. A captureBatch that throws emits no event.
// §8 Write-gate telemetry: emitGateAdmit/emitGateReject from DrawerStore.gatedCaptureBody.
// §9 Metric timestamps: addKGFact and addTunnel stamp add_count with the noun's own
//    filedAt in epoch seconds. Drawer and KG-fact query metrics carry a wall-clock ts
//    inside the read's own window. With monitoring OFF, no query emits a sample.
//
// This file holds the outer suite. Each § suite is nested in it from its own
// LocusKitTelemetrySuite+<Suite>.swift file; the capturing sink and the shared
// helpers are in LocusKitTelemetrySuite+CapturingSink.swift,
// LocusKitTelemetrySuite+Support.swift and
// LocusKitTelemetrySuite+MetricTimestampSupport.swift.
//
// ISOLATION STRATEGY
// These tests install a capturing sink and flip the global Intellectus
// singleton. Swift Testing runs test functions concurrently by default;
// concurrent tests that manipulate the same global enabled/sink state
// produce phantom extra metric counts in each other's sinks.
//
// Two-layer solution:
//
// Layer 1 — intra-suite: The outer LocusKitTelemetrySuite carries
// `.serialized`, so no two tests in this suite run at the same time.
//
// Layer 2 — cross-file isolation: each test creates a fresh estate with
// a unique UUID and the capturing sink filters by estate tag. Concurrent
// tests operating on different estates are invisible to each other's
// assertions. A local `withIntellectusLock` block gates each test body
// where the singleton enabled/sink state must be stable.
//
// All test functions are declared `async` to use withIntellectusLock
// uniformly. The lock uses cooperative async suspension (CheckedContinuation
// actor queue) — no thread is blocked, so this is safe under Swift 6
// strict concurrency and the cooperative thread pool.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

// MARK: - Top-level serialised suite

// `.serialized` enforces sequential execution across all child tests and
// nested suites. No test in this suite runs concurrently with any other
// WITHIN this suite.
//
// Additionally, every test function acquires the process-wide
// intellectusTestMutex (defined in IntellectusTestLock.swift). This
// prevents races with tests in OTHER suites (DrawerStoreTests,
// KGFactStoreTests, TunnelTests, etc.) that call emitting functions
// and run concurrently in the default parallel runner.
// `.serialized` alone is not sufficient across suite boundaries.
@Suite("LocusKit Telemetry (cp-locuskit-report)", .serialized, .scratchDirectory)
struct LocusKitTelemetrySuite {
}
