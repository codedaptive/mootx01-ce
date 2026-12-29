// SynapseKitTelemetryEnabledTests.swift
//
// §2 of the VectorStore telemetry tests: the enabled gate. Isolation rules and the shared helpers:
// SynapseKitTestSupport+Telemetry.swift.

import Foundation
import Testing
import EngramLib
import PersistenceKit
@testable import SynapseKit
import IntellectusLib

// MARK: - §2 Enabled gate

/// With monitoring ON and a capturing sink, each VectorStore
/// operation must emit the expected number of metrics.
@Suite("§2 SynapseKitTelemetry — enabled gate", .serialized, .scratchDirectory)
struct SynapseKitTelemetryEnabledTests {

    /// addVector must emit exactly one metric when monitoring is enabled.
    @Test("addVector emits exactly one metric when monitoring is enabled")
    func addVectorEmitsOneMetric() async throws {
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

            // Only assert on synapsekit.* emissions; lower-layer kits may
            // emit substrate.* metrics via the same enabled sink.
            #expect(sink.count(prefix: "synapsekit.") == 1,
                "addVector must emit exactly one synapsekit.* metric; got \(sink.count(prefix: "synapsekit."))")
        }
    }

    /// findNearest must emit exactly two metrics (latency + result count)
    /// when monitoring is enabled.
    @Test("findNearest emits exactly two metrics when monitoring is enabled")
    func findNearestEmitsTwoMetrics() async throws {
        let store = try await makeFreshStore()
        try await withTelemetryCapture { sink in
            try await GlobalTestLock.shared.withLock {
                // Insert with monitoring off so addVector does not contaminate
                // the findNearest count assertion.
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

            // Count only synapsekit.* metrics. Lower-layer kits (e.g.
            // SubstrateKernel via EngramLib) may emit their own metrics
            // into this capture when monitoring is enabled.
            let vkCount = sink.count(prefix: "synapsekit.")
            #expect(vkCount == 2,
                "findNearest must emit 2 synapsekit.* metrics (latency + result_count); got \(vkCount)")
        }
    }

    /// findByKeyword must emit exactly one metric when monitoring is enabled.
    @Test("findByKeyword emits exactly one metric when monitoring is enabled")
    func findByKeywordEmitsOneMetric() async throws {
        let store = try await makeFreshStore()
        try await withTelemetryCapture { sink in
            try await GlobalTestLock.shared.withLock {
                Intellectus.setEnabled(true)
                defer { Intellectus.setEnabled(false) }

                _ = try await store.findByKeyword("drawer", limit: 10)
            }

            #expect(sink.count(prefix: "synapsekit.") == 1,
                "findByKeyword must emit exactly one synapsekit.* metric; got \(sink.count(prefix: "synapsekit."))")
        }
    }
}
