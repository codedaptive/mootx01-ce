// LocusKitTelemetrySuite+DrawerCaptureEmissionTests.swift
// The §2 drawer capture emissions suite of LocusKitTelemetrySuite.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension LocusKitTelemetrySuite {
    // MARK: - §2 Drawer capture emissions

    @Suite("§2 LocusKitTelemetry — drawer capture emissions", .scratchDirectory)
    struct DrawerCaptureEmissionTests {

        /// addDrawer emits exactly 2 metrics per call: capture_latency_ms + capture_count.
        /// Estate-filtered to isolate from concurrent tests in other suites.
        @Test("addDrawer emits capture_latency_ms and capture_count when enabled")
        func addDrawerEmitsBothMetrics() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let store = try await makeInMemoryStore()
                let estateTag = await store.estateUuid.uuidString
                let drawer = sampleDrawer()
                try await store.addDrawer(drawer, now: Date(timeIntervalSince1970: 1_000_000))

                // Filter by this test's estate UUID to exclude emissions from
                // concurrent tests that use different stores.
                let latencyCount = sink.count(named: "locuskit.drawer.capture_latency_ms", forEstate: estateTag)
                let captureCount = sink.count(named: "locuskit.drawer.capture_count", forEstate: estateTag)
                #expect(latencyCount == 1,
                    "addDrawer must emit exactly 1 capture_latency_ms for this estate; got \(latencyCount)")
                #expect(captureCount == 1,
                    "addDrawer must emit exactly 1 capture_count for this estate; got \(captureCount)")
            }
        }

        /// capture_count value is 1.0 per call.
        @Test("capture_count metric value is 1.0 per addDrawer call")
        func captureCountValueIsOne() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let store = try await makeInMemoryStore()
                let estateTag = await store.estateUuid.uuidString
                try await store.addDrawer(sampleDrawer(id: "x1"), now: Date(timeIntervalSince1970: 1_000_000))

                guard let sample = sink.metrics(named: "locuskit.drawer.capture_count", forEstate: estateTag).first,
                      case let .metric(_, value, _, _) = sample else {
                    Issue.record("no capture_count metric emitted for estate \(estateTag)")
                    return
                }
                #expect(value == 1.0,
                    "capture_count value must be 1.0; got \(value)")
            }
        }

        /// Two addDrawer calls on the same store emit two capture_count metrics for that estate.
        @Test("two addDrawer calls emit two capture_count metrics")
        func twoAddDrawerCallsEmitTwoMetrics() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let store = try await makeInMemoryStore()
                let estateTag = await store.estateUuid.uuidString
                try await store.addDrawer(sampleDrawer(id: "a1"), now: Date(timeIntervalSince1970: 1_000_000))
                try await store.addDrawer(sampleDrawer(id: "a2"), now: Date(timeIntervalSince1970: 1_000_001))

                // Filter by estate tag to exclude any concurrent test emissions.
                let captureCount = sink.count(named: "locuskit.drawer.capture_count", forEstate: estateTag)
                #expect(captureCount == 2,
                    "two addDrawer calls on estate \(estateTag) must produce 2 capture_count metrics; got \(captureCount)")
            }
        }

        /// capture_latency_ms is non-negative.
        @Test("capture_latency_ms metric value is non-negative")
        func captureLatencyIsNonNegative() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let store = try await makeInMemoryStore()
                let estateTag = await store.estateUuid.uuidString
                try await store.addDrawer(sampleDrawer(), now: Date(timeIntervalSince1970: 1_000_000))

                guard let sample = sink.metrics(named: "locuskit.drawer.capture_latency_ms", forEstate: estateTag).first,
                      case let .metric(_, value, _, _) = sample else {
                    Issue.record("no capture_latency_ms metric emitted for estate \(estateTag)")
                    return
                }
                #expect(value >= 0.0,
                    "capture_latency_ms must be non-negative; got \(value)")
            }
        }
    }
}
