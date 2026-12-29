// SynapseKitTelemetryShapeTests+KeywordAndBatch.swift
//
// SynapseKitTelemetryShapeTests: the findByKeyword metric shape, and the batch size of addPayloads
// counting shadow rows. The suite: SynapseKitTelemetryShapeTests.swift. Isolation rules and the shared
// helpers: SynapseKitTestSupport+Telemetry.swift.

import Foundation
import Testing
import EngramLib
import PersistenceKit
@testable import SynapseKit
import IntellectusLib

extension SynapseKitTelemetryShapeTests {
    /// findByKeyword emits synapsekit.search.keyword_result_count with
    /// the correct count.
    @Test("findByKeyword emits keyword_result_count with correct shape")
    func findByKeywordMetricShape() async throws {
        let store = try await makeFreshStore()
        try await withTelemetryCapture { sink in
            try await GlobalTestLock.shared.withLock {
                // Populate store with monitoring off.
                Intellectus.setEnabled(false)
                for i in 1...3 {
                    try await store.addVector(
                        itemID: "drawer-\(i)",
                        engram: testEngram,
                        modelID: "minilm",
                        modelVersion: "1.0",
                        filedAt: Date(timeIntervalSince1970: 1_700_000_000 + Double(i))
                    )
                }

                Intellectus.setEnabled(true)
                defer { Intellectus.setEnabled(false) }

                _ = try await store.findByKeyword("drawer", limit: 10)
            }

            // Find the keyword metric by name and shape, as in the
            // insert-shape test above, not by position in the capture.
            let vkSamples = sink.samples(prefix: "synapsekit.")
            let hasShapedKeywordMetric = vkSamples.contains { s in
                guard case let .metric(name, value, tags, _) = s else { return false }
                return name == "synapsekit.search.keyword_result_count"
                    && value == 3.0
                    && tags["kit"] == "SynapseKit"
            }
            #expect(hasShapedKeywordMetric,
                "findByKeyword must emit synapsekit.search.keyword_result_count=3 with kit=SynapseKit")
        }
    }

    /// addPayloads tags synapsekit.index.batch_insert_latency_ms with the
    /// number of inputs it was given, rows routed into a building shadow
    /// generation included (SYNAPSEKIT_SPEC § 8). The batch holds two shadow rows
    /// and one serving row, so a tag that counts only the serving rows (1) or
    /// only the shadow rows (2) fails. The Rust twin,
    /// add_payloads_batch_size_counts_shadow_rows, asserts the same.
    @Test("addPayloads tags batch_insert_latency_ms with the full batch size, shadow-generation rows included")
    func addPayloadsBatchSizeCountsShadowRows() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage)
        let filedAt = Date(timeIntervalSince1970: 1_700_000_000)
        func input(_ itemID: String, _ modelID: String) -> VectorPayloadInput {
            VectorPayloadInput(itemID: itemID, vectorIndex: 0,
                               payload: VectorPayload(floats: [0.1, 0.2, 0.3]),
                               modelID: modelID, modelVersion: "1.0", filedAt: filedAt)
        }
        func generations(_ itemID: String) async throws -> [Int64] {
            try await storage.rowStore.query(table: "vectors",
                where: .eq(Column(table: "vectors", name: "item_id"), .text(itemID)),
                orderBy: [], limit: nil, offset: nil)
                .compactMap { if case .int(let g)? = $0["generation"] { return g } else { return nil } }
        }
        // Seed before binding a capture, so only the mixed batch is captured.
        try await store.addPayloads([input("serving-0", "serving-m"), input("shadow-0", "shadow-m")])
        let shadows = try await store.beginShadowGeneration(modelIDs: ["shadow-m"])
        #expect(shadows["shadow-m"] == 1, "setup: shadow-m's first shadow must be generation 1")

        try await withTelemetryCapture { sink in
            try await GlobalTestLock.shared.withLock {
                Intellectus.setEnabled(true)
                defer { Intellectus.setEnabled(false) }
                try await store.addPayloads([
                    input("shadow-1", "shadow-m"),
                    input("serving-1", "serving-m"),
                    input("shadow-2", "shadow-m"),
                ])
            }

            // The batch was mixed: its shadow-m rows went to the shadow
            // generation and its serving-m row to the serving one.
            #expect(try await generations("shadow-1") == [1], "shadow-1 must land in the shadow generation")
            #expect(try await generations("shadow-2") == [1], "shadow-2 must land in the shadow generation")
            #expect(try await generations("serving-1") == [0], "serving-1 must land in the serving generation")

            let batchSamples = sink.samples(prefix: "synapsekit.index.batch_insert_latency_ms")
            #expect(batchSamples.count == 1,
                "addPayloads must emit exactly one batch_insert_latency_ms; got \(batchSamples.count)")
            guard case let .metric(_, value, tags, _)? = batchSamples.first else {
                Issue.record("expected a batch_insert_latency_ms metric; got \(batchSamples)")
                return
            }
            #expect(value >= 0.0, "batch latency must be non-negative; got \(value)")
            #expect(tags["kit"] == "SynapseKit")
            #expect(tags["batch_size"] == "3",
                "batch_size must count all 3 inputs, the 2 shadow rows included; got \(tags["batch_size"] ?? "nil")")
        }
    }
}
