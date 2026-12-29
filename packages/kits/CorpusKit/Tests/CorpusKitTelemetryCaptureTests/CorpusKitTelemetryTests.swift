// CorpusKitTelemetryTests.swift
//
// Integration tests for the IntellectusLib telemetry that CorpusKit emits.
//
// §1 Disabled gate (this file): with monitoring OFF, CorpusKit operations must
//    not emit any metrics and results must be unchanged.
// §2 Enabled gate (CorpusKitTelemetryEnabledTests.swift): with monitoring ON and a
//    capturing sink, the correct metrics arrive with the expected shapes after each operation.
// §3 Metric shapes (CorpusKitTelemetryShapeTests.swift): tags, names, and values conform to the
// corpuskit.* namespace.
// §4 Conformance (CorpusKitTelemetryConformanceTests.swift): results are byte-identical
//    whether or not monitoring is enabled — telemetry MUST NOT affect CorpusKit behaviour.
//
// Global singleton isolation and the serialized parent suite `CorpusKitTelemetryCapture`
// that every suite of this target joins: CorpusKitTelemetryCapture.swift.

import Foundation
import Synchronization
import CorpusKitTestSupport
import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
@testable import CorpusKit
import IntellectusLib
import SynapseKit

// MARK: - §1 Disabled gate

extension CorpusKitTelemetryCapture {
/// With monitoring OFF, CorpusKit operations must not emit any
/// samples into the installed sink.
@Suite("§1 CorpusKitTelemetry — disabled gate", .serialized, .scratchDirectory)
struct CorpusKitTelemetryDisabledTests {

    /// BundleStore.insert must not emit when monitoring is disabled.
    @Test("no metric emitted by BundleStore.insert when monitoring is disabled")
    func insertNoMetricWhenDisabled() async throws {
        let store = try await makeFreshBundleStore()

        try await GlobalTestLock.shared.withLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(false)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }
            try await store.insert([makeTestChunk()], now: telemetryInsertNow)

            #expect(sink.count == 0,
                "BundleStore.insert must not emit when monitoring is disabled")

        }
    }

    /// HybridRecall.recall must not emit when monitoring is disabled.
    @Test("no metric emitted by HybridRecall.recall when monitoring is disabled")
    func recallNoMetricWhenDisabled() async throws {
        // Build fresh VectorStore + BundleStore + InvertedIndexStore for a recall call.
        let storage = try await makeFreshStorage()
        try await storage.migrate(to: BundleStore.schemaDeclaration)
        try await storage.migrate(to: CorpusErasureStore.schemaDeclaration)
        try await storage.migrate(to: VectorStore.schemaDeclaration)
        try await storage.migrate(to: InvertedIndexStore.schemaDeclaration)
        let bundleStore = BundleStore(storage: storage)
        let vectorStore = try VectorStore.shared(for: storage)
        let invertedIndex = try await InvertedIndexStore.openForStorage(storage: storage)
        try await invertedIndex.open()

        let probe = Engram(
            blocks: 0xCAFE_BABE_DEAD_BEEF,
                    0x0123_4567_89AB_CDEF,
                    0xFFFF_0000_FFFF_0000,
                    0x0000_FFFF_0000_FFFF
        )

        try await GlobalTestLock.shared.withLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(false)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }
            _ = try await HybridRecall.recall(
                probe: probe,
                query: "test query",
                modelID: "corpus-deterministic-v1",
                limit: 5,
                vectorStore: vectorStore,
                invertedIndex: invertedIndex,
                bundleStore: bundleStore
            )

            #expect(sink.count == 0,
                "HybridRecall.recall must not emit when monitoring is disabled")

        }
    }
}
}
