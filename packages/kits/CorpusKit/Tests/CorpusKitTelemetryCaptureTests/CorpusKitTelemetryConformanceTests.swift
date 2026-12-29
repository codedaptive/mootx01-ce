// Past 150 lines: the §4 conformance gate, two disabled-versus-enabled comparisons, the HybridRecall one alone about 115 lines of fixture and recall; split, a file would hold one test.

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

// MARK: - §4 Conformance gate

extension CorpusKitTelemetryCapture {
/// CorpusKit results are byte-identical whether or not monitoring
/// is enabled. Telemetry MUST NOT alter chunk content, result ordering,
/// or counts.
@Suite("§4 CorpusKitTelemetry — conformance (results unchanged by telemetry)", .serialized, .scratchDirectory)
struct CorpusKitTelemetryConformanceTests {

    /// HybridRecall.recall returns the same results with monitoring
    /// disabled vs enabled.
    ///
    /// Uses a SINGLE store populated once (with monitoring OFF), then
    /// calls recall twice on the same data — once with monitoring off
    /// and once with monitoring on. This eliminates the UUID non-
    /// determinism that would arise from building two independent stores
    /// with randomly-generated chunk IDs. Results must be identical.
    @Test("HybridRecall.recall results are identical with monitoring disabled and enabled")
    func recallResultsUnchangedByTelemetry() async throws {
        let probe = Engram(
            blocks: 0xAAAA_AAAA_AAAA_AAAA,
                    0xBBBB_BBBB_BBBB_BBBB,
                    0xCCCC_CCCC_CCCC_CCCC,
                    0xDDDD_DDDD_DDDD_DDDD
        )

        // Build one shared store with monitoring OFF.
        // All chunk IDs are deterministic (Chunk.deriveID from fixed inputs).
        let storage = try await makeFreshStorage()
        try await storage.migrate(to: BundleStore.schemaDeclaration)
        try await storage.migrate(to: CorpusErasureStore.schemaDeclaration)
        try await storage.migrate(to: VectorStore.schemaDeclaration)
        try await storage.migrate(to: InvertedIndexStore.schemaDeclaration)
        let bundleStore = BundleStore(storage: storage)
        let vectorStore = try VectorStore.shared(for: storage)
        let invertedIndex = try await InvertedIndexStore.openForStorage(storage: storage)
        try await invertedIndex.open()

        // Fixed inputs — same IDs computed both times the test runs.
        let fixtures: [(String, String, Engram)] = [
            ("doc", "hello one",
             Engram(blocks: 0x1111_1111_1111_1111, 0x2222_2222_2222_2222,
                           0x3333_3333_3333_3333, 0x4444_4444_4444_4444)),
            ("doc", "hello two",
             Engram(blocks: 0x5555_5555_5555_5555, 0x6666_6666_6666_6666,
                           0x7777_7777_7777_7777, 0x8888_8888_8888_8888)),
            ("doc", "hello three",
             Engram(blocks: 0x9999_9999_9999_9999, 0xAAAA_AAAA_AAAA_AAAA,
                           0xBBBB_BBBB_BBBB_BBBB, 0xCCCC_CCCC_CCCC_CCCC)),
        ]
        let ingestNow = Date(timeIntervalSince1970: 1_700_000_000)
        let offResults = Mutex<[ScoredChunk]>([])
        try await GlobalTestLock.shared.withLock {
            for (sourceID, text, eng) in fixtures {
                // Use content-addressed IDs so both recall calls see the same UUIDs.
                let chunkID = Chunk.deriveID(sourceID: sourceID, startOffset: 0, text: text)
                let chunk = Chunk(
                    id: chunkID,
                    sourceID: sourceID,
                    startOffset: 0,
                    length: text.count,
                    text: text,
                    hlc: .zero,
                    metadata: [:]
                )
                try await bundleStore.insert([chunk], now: telemetryInsertNow)
                try await invertedIndex.index(
                    itemID: chunkID.uuidString,
                    tokens: CorpusDefaultTokenizer().keywordTokens(text)
                )
                try await vectorStore.addVector(
                    itemID: chunkID.uuidString,
                    engram: eng,
                    modelID: "m",
                    modelVersion: "1",
                    filedAt: ingestNow
                )
            }

            // Run recall with monitoring OFF.
            let results = try await HybridRecall.recall(
                probe: probe,
                query: "hello",
                modelID: "m",
                limit: 5,
                vectorStore: vectorStore,
                invertedIndex: invertedIndex,
                bundleStore: bundleStore
            )
            offResults.withLock { $0 = results }
        }

        // Run recall again with monitoring ON on the same store.
        try await GlobalTestLock.shared.withLock {
            let resultsOff = offResults.withLock { $0 }
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }
            let resultsOn = try await HybridRecall.recall(
                probe: probe,
                query: "hello",
                modelID: "m",
                limit: 5,
                vectorStore: vectorStore,
                invertedIndex: invertedIndex,
                bundleStore: bundleStore
            )

            // Results must be identical regardless of monitoring state.
            #expect(resultsOff.count == resultsOn.count,
                "recall must return same count with monitoring off and on")
            for i in 0..<resultsOff.count {
                #expect(resultsOff[i].chunk.id == resultsOn[i].chunk.id,
                    "result[\(i)].chunk.id must match; off=\(resultsOff[i].chunk.id) on=\(resultsOn[i].chunk.id)")
                #expect(resultsOff[i].score == resultsOn[i].score,
                    "result[\(i)].score must match; off=\(resultsOff[i].score) on=\(resultsOn[i].score)")
            }

            // Monitoring was on: at least some metrics were emitted.
            #expect(sink.count > 0,
                "at least one metric must be emitted when monitoring is enabled")

        }
    }

    /// BundleStore.insert + get round-trip preserves chunk content
    /// regardless of monitoring state.
    @Test("BundleStore.insert/get round-trip is identical with monitoring disabled and enabled")
    func insertGetRoundTripUnchangedByTelemetry() async throws {
        let chunk = makeTestChunk()

        // With monitoring OFF.
        let storeOff = try await makeFreshBundleStore()
        try await GlobalTestLock.shared.withLock {
            try await storeOff.insert([chunk], now: telemetryInsertNow)
        }
        let fetchedOff = try await storeOff.get(id: chunk.id)

        // With monitoring ON.
        let storeOn = try await makeFreshBundleStore()
        try await GlobalTestLock.shared.withLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }
            try await storeOn.insert([chunk], now: telemetryInsertNow)
            let fetchedOn = try await storeOn.get(id: chunk.id)

            #expect(fetchedOff?.id == chunk.id,
                "get must return the exact chunk with monitoring off")
            #expect(fetchedOn?.id == chunk.id,
                "get must return the exact chunk with monitoring on")
            #expect(fetchedOff?.text == chunk.text,
                "chunk text must be preserved with monitoring off")
            #expect(fetchedOn?.text == chunk.text,
                "chunk text must be preserved with monitoring on")

        }
    }
}
}
