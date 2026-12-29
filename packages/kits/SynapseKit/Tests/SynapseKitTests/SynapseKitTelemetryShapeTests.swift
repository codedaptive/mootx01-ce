// SynapseKitTelemetryShapeTests.swift
//
// §3 of the VectorStore telemetry tests: metric shapes of addVector and findNearest. findByKeyword and
// the batch size: +KeywordAndBatch. Isolation rules and the shared helpers:
// SynapseKitTestSupport+Telemetry.swift.

import Foundation
import Testing
import EngramLib
import PersistenceKit
@testable import SynapseKit
import IntellectusLib

// MARK: - §3 Metric shapes

/// The emitted metrics must carry the expected names, tags, and
/// value shapes. Verifies the synapsekit.* namespace contract.
@Suite("§3 SynapseKitTelemetry — metric shapes", .serialized, .scratchDirectory)
struct SynapseKitTelemetryShapeTests {
    /// addVector emits synapsekit.index.insert_latency_ms with positive
    /// value and kit + model_id tags.
    @Test("addVector emits insert_latency_ms with correct shape")
    func addVectorLatencyMetricShape() async throws {
        let store = try await makeFreshStore()
        try await withTelemetryCapture { sink in
            try await GlobalTestLock.shared.withLock {
                Intellectus.setEnabled(true)
                defer { Intellectus.setEnabled(false) }

                try await store.addVector(
                    itemID: "d1",
                    engram: testEngram,
                    modelID: "minilm",
                    modelVersion: "1.0",
                    filedAt: Date(timeIntervalSince1970: 1_700_000_000)
                )
            }

            // Assert the correctly-shaped metric EXISTS among the captured
            // samples rather than assuming it is sink.first. Selecting by
            // name and shape keeps the assertion precise, since a wrongly
            // shaped metric still fails, without depending on the order
            // in which the capture received them.
            let vkSamples = sink.samples(prefix: "synapsekit.")
            let hasShapedInsertMetric = vkSamples.contains { s in
                guard case let .metric(name, value, tags, _) = s else { return false }
                return name == "synapsekit.index.insert_latency_ms"
                    && value >= 0.0
                    && tags["kit"] == "SynapseKit"
                    && tags["model_id"] == "minilm"
            }
            #expect(hasShapedInsertMetric,
                "addVector must emit synapsekit.index.insert_latency_ms with value>=0, kit=SynapseKit, model_id=minilm")
        }
    }

    /// findNearest emits synapsekit.search.latency_ms and
    /// synapsekit.search.result_count with correct shapes.
    @Test("findNearest emits search latency and result count with correct shapes")
    func findNearestMetricShapes() async throws {
        let store = try await makeFreshStore()
        try await withTelemetryCapture { sink in
            try await GlobalTestLock.shared.withLock {
                // Populate store with monitoring off to avoid contaminating the capture.
                Intellectus.setEnabled(false)
                try await store.addVector(
                    itemID: "d1",
                    engram: testEngram,
                    modelID: "minilm",
                    modelVersion: "1.0",
                    filedAt: Date(timeIntervalSince1970: 1_700_000_000)
                )

                // Now enable monitoring and run the search.
                Intellectus.setEnabled(true)
                defer { Intellectus.setEnabled(false) }

                _ = try await store.findNearest(probe: testEngram, modelID: "minilm", limit: 5)
            }

            // Filter to synapsekit.* metrics only. Lower-layer kits (e.g.
            // SubstrateKernel via EngramLib) may emit their own metrics
            // into this capture; we assert only on the SynapseKit namespace.
            let vkSamples = sink.samples(prefix: "synapsekit.")
            #expect(vkSamples.count == 2,
                "findNearest must emit exactly 2 synapsekit.* metrics; got \(vkSamples.count)")

            // First SynapseKit metric: latency.
            if vkSamples.count >= 1,
               case let .metric(name, value, tags, _) = vkSamples[0] {
                #expect(name == "synapsekit.search.latency_ms",
                    "first synapsekit.* metric must be synapsekit.search.latency_ms")
                #expect(value >= 0.0, "latency_ms must be non-negative")
                #expect(tags["kit"] == "SynapseKit")
                #expect(tags["model_id"] == "minilm")
            }

            // Second SynapseKit metric: result count.
            if vkSamples.count >= 2,
               case let .metric(name, value, tags, _) = vkSamples[1] {
                #expect(name == "synapsekit.search.result_count",
                    "second synapsekit.* metric must be synapsekit.search.result_count")
                // One vector was inserted for "minilm"; findNearest returns 1.
                #expect(value == 1.0,
                    "result_count must equal number of matches returned; got \(value)")
                #expect(tags["kit"] == "SynapseKit")
                #expect(tags["model_id"] == "minilm")
            }
        }
    }
}
