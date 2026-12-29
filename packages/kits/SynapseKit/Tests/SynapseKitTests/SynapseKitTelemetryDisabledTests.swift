// SynapseKitTelemetryDisabledTests.swift
//
// §1 of the VectorStore telemetry tests: the disabled gate. Isolation rules and the shared helpers:
// SynapseKitTestSupport+Telemetry.swift.

import Foundation
import Testing
import EngramLib
import PersistenceKit
@testable import SynapseKit
import IntellectusLib

// MARK: - §1 Disabled gate

/// With monitoring OFF, VectorStore operations must not emit any
/// samples into the body's capture. Results must be identical to
/// those produced with monitoring enabled (§4 conformance).
@Suite("§1 SynapseKitTelemetry — disabled gate", .serialized, .scratchDirectory)
struct SynapseKitTelemetryDisabledTests {

    /// addVector must not emit when monitoring is disabled.
    @Test("no metric emitted by addVector when monitoring is disabled")
    func addVectorNoMetricWhenDisabled() async throws {
        let store = try await makeFreshStore()
        try await withTelemetryCapture { sink in
            try await GlobalTestLock.shared.withLock {
                Intellectus.setEnabled(false)

                try await store.addVector(
                    itemID: "d1",
                    engram: testEngram,
                    modelID: "minilm",
                    modelVersion: "1.0",
                    filedAt: Date(timeIntervalSince1970: 1_700_000_000)
                )
            }

            #expect(sink.count == 0,
                "addVector must not emit when monitoring is disabled")
        }
    }

    /// findNearest must not emit when monitoring is disabled.
    @Test("no metric emitted by findNearest when monitoring is disabled")
    func findNearestNoMetricWhenDisabled() async throws {
        let store = try await makeFreshStore()
        try await withTelemetryCapture { sink in
            try await GlobalTestLock.shared.withLock {
                Intellectus.setEnabled(false)

                try await store.addVector(
                    itemID: "d1",
                    engram: testEngram,
                    modelID: "minilm",
                    modelVersion: "1.0",
                    filedAt: Date(timeIntervalSince1970: 1_700_000_000)
                )
                _ = try await store.findNearest(probe: testEngram, modelID: "minilm", limit: 5)
            }

            #expect(sink.count == 0,
                "findNearest must not emit when monitoring is disabled")
        }
    }

    /// findByKeyword must not emit when monitoring is disabled.
    @Test("no metric emitted by findByKeyword when monitoring is disabled")
    func findByKeywordNoMetricWhenDisabled() async throws {
        let store = try await makeFreshStore()
        try await withTelemetryCapture { sink in
            try await GlobalTestLock.shared.withLock {
                Intellectus.setEnabled(false)

                _ = try await store.findByKeyword("drawer", limit: 10)
            }

            #expect(sink.count == 0,
                "findByKeyword must not emit when monitoring is disabled")
        }
    }
}
