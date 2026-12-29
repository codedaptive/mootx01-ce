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

// MARK: - §2 Enabled gate

extension CorpusKitTelemetryCapture {
/// With monitoring ON and a capturing sink, each CorpusKit
/// operation must emit the expected number of metrics.
@Suite("§2 CorpusKitTelemetry — enabled gate", .serialized, .scratchDirectory)
struct CorpusKitTelemetryEnabledTests {

    /// BundleStore.insert must emit exactly two metrics (latency + chunk_count)
    /// when monitoring is enabled.
    @Test("BundleStore.insert emits exactly two corpuskit.* metrics when monitoring is enabled")
    func insertEmitsTwoMetrics() async throws {
        let store = try await makeFreshBundleStore()

        try await GlobalTestLock.shared.withLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }
            try await store.insert([makeTestChunk()], now: telemetryInsertNow)

            // Filter to corpuskit.* to exclude lower-layer emissions.
            let ckCount = sink.count(prefix: "corpuskit.")
            #expect(ckCount == 2,
                "BundleStore.insert must emit 2 corpuskit.* metrics (latency + chunk_count); got \(ckCount)")

        }
    }

    /// HybridRecall.recall must emit exactly four corpuskit.* metrics
    /// (latency + vector_result_count + keyword_result_count + result_count)
    /// when monitoring is enabled.
    @Test("HybridRecall.recall emits exactly four corpuskit.* metrics when monitoring is enabled")
    func recallEmitsFourMetrics() async throws {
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
            Intellectus.setEnabled(true)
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

            // Filter to corpuskit.* metrics only. Lower-layer kits
            // (SynapseKit, SubstrateKernel via EngramLib) may emit their
            // own metrics into this sink when monitoring is enabled.
            let ckCount = sink.count(prefix: "corpuskit.")
            #expect(ckCount == 4,
                "HybridRecall.recall must emit 4 corpuskit.* metrics; got \(ckCount)")

        }
    }
}
}
