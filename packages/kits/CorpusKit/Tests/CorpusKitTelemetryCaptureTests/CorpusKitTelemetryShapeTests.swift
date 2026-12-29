// Past 150 lines: the §3 metric-shape checks, one for BundleStore.insert and one for HybridRecall.recall, each building its own store and capturing sink; split, a file would hold one test.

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

// MARK: - §3 Metric shapes

extension CorpusKitTelemetryCapture {
/// The emitted metrics must carry the expected names, tags, and
/// value shapes. Verifies the corpuskit.* namespace contract
/// (CORPUSKIT_REPORT_001).
@Suite("§3 CorpusKitTelemetry — metric shapes", .serialized, .scratchDirectory)
struct CorpusKitTelemetryShapeTests {

    /// BundleStore.insert emits corpuskit.ingest.latency_ms with
    /// non-negative value and kit tag, plus corpuskit.ingest.chunk_count
    /// matching the input batch size.
    @Test("BundleStore.insert emits ingest metrics with correct shapes")
    func insertMetricShapes() async throws {
        let store = try await makeFreshBundleStore()
        // Insert a batch of 3 chunks.
        let chunks = (1...3).map { i in
            Chunk(
                id: UUID(),
                sourceID: "s",
                startOffset: i * 10,
                length: 10,
                text: "chunk \(i)",
                hlc: .zero,
                metadata: [:]
            )
        }

        try await GlobalTestLock.shared.withLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }
            try await store.insert(chunks, now: telemetryInsertNow)

            // Filter to corpuskit.* metrics only.
            let ckSamples = sink.samples(prefix: "corpuskit.")
            #expect(ckSamples.count == 2,
                "insert must emit exactly 2 corpuskit.* metrics; got \(ckSamples.count)")

            // First metric: latency.
            if ckSamples.count >= 1,
               case let .metric(name, value, tags, _) = ckSamples[0] {
                #expect(name == "corpuskit.ingest.latency_ms",
                    "first metric must be corpuskit.ingest.latency_ms; got \(name)")
                #expect(value >= 0.0,
                    "latency_ms must be non-negative; got \(value)")
                #expect(tags["kit"] == "CorpusKit",
                    "ingest latency must carry kit=CorpusKit tag")
            }

            // Second metric: chunk count.
            if ckSamples.count >= 2,
               case let .metric(name, value, tags, _) = ckSamples[1] {
                #expect(name == "corpuskit.ingest.chunk_count",
                    "second metric must be corpuskit.ingest.chunk_count; got \(name)")
                #expect(value == 3.0,
                    "chunk_count must equal batch size 3; got \(value)")
                #expect(tags["kit"] == "CorpusKit",
                    "chunk_count must carry kit=CorpusKit tag")
            }

        }
    }

    /// HybridRecall.recall emits corpuskit.recall.* metrics with
    /// correct names, tags, and value shapes.
    @Test("HybridRecall.recall emits recall metrics with correct shapes")
    func recallMetricShapes() async throws {
        // Build a corpus with one chunk + vector so that result counts
        // are predictable.
        let storage = try await makeFreshStorage()
        try await storage.migrate(to: BundleStore.schemaDeclaration)
        try await storage.migrate(to: CorpusErasureStore.schemaDeclaration)
        try await storage.migrate(to: VectorStore.schemaDeclaration)
        try await storage.migrate(to: InvertedIndexStore.schemaDeclaration)
        let bundleStore = BundleStore(storage: storage)
        let vectorStore = try VectorStore.shared(for: storage)
        let invertedIndex = try await InvertedIndexStore.openForStorage(storage: storage)
        try await invertedIndex.open()

        // Insert one chunk and its vector with monitoring OFF so the
        // ingest metrics don't contaminate the recall assertion.
        let chunkID = UUID()
        let chunk = Chunk(
            id: chunkID,
            sourceID: "doc-1",
            startOffset: 0,
            length: 5,
            text: "hello",
            hlc: .zero,
            metadata: [:]
        )
        try await GlobalTestLock.shared.withLock {
            try await bundleStore.insert([chunk], now: telemetryInsertNow)
        }
        try await invertedIndex.index(
            itemID: chunkID.uuidString,
            tokens: CorpusDefaultTokenizer().keywordTokens(chunk.text)
        )
        let probe = Engram(
            blocks: 0xAAAA_AAAA_AAAA_AAAA,
                    0xBBBB_BBBB_BBBB_BBBB,
                    0xCCCC_CCCC_CCCC_CCCC,
                    0xDDDD_DDDD_DDDD_DDDD
        )
        try await vectorStore.addVector(
            itemID: chunkID.uuidString,
            engram: probe,
            modelID: "test-model",
            modelVersion: "1.0",
            filedAt: Date(timeIntervalSince1970: 1_700_000_000)
        )

        // Now enable monitoring and run recall.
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
                query: "hello",
                modelID: "test-model",
                limit: 5,
                vectorStore: vectorStore,
                invertedIndex: invertedIndex,
                bundleStore: bundleStore
            )

            // Filter to corpuskit.* metrics only.
            let ckSamples = sink.samples(prefix: "corpuskit.")
            #expect(ckSamples.count == 4,
                "recall must emit exactly 4 corpuskit.* metrics; got \(ckSamples.count)")

            // Verify each metric by name. The order matches the emit sequence.
            let expectedNames = [
                "corpuskit.recall.latency_ms",
                "corpuskit.recall.vector_result_count",
                "corpuskit.recall.keyword_result_count",
                "corpuskit.recall.result_count",
            ]
            for (i, expected) in expectedNames.enumerated() {
                guard ckSamples.count > i,
                      case let .metric(name, value, tags, _) = ckSamples[i] else { continue }
                #expect(name == expected,
                    "metric[\(i)] must be \(expected); got \(name)")
                #expect(value >= 0.0,
                    "\(name) must be non-negative; got \(value)")
                #expect(tags["kit"] == "CorpusKit",
                    "\(name) must carry kit=CorpusKit tag")
            }

        }
    }
}
}
