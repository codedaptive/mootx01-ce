// FusionTests: hybrid recall tests. The suite and its traits are declared in FusionTests.swift.
// Past 150 lines: the two HybridRecall conformance pins, the RRF formula on a fixed three-item corpus and the SQLite-backed recall; one fusion path.

import CorpusKitTestSupport
import Testing
import Foundation
import SubstrateTypes
@testable import CorpusKit
import SynapseKit
import PersistenceKitSQLite
import PersistenceKit
import EngramLib

extension FusionTests {
    // ── 9. HybridRecall conformance (regression pin) ──────────────────
    //
    // This test pins the RRF formula output for the standard two-lane
    // HybridRecall configuration (vectorWeight=0.6, keywordWeight=0.4,
    // rrfK=60). It verifies the refactored path through Fusion produces
    // the same ordering and scores as the documented formula applied
    // directly, for a fixed synthetic corpus.
    //
    // The corpus: three items with known Hamming distances and BM25 ranks.
    //   item-A: vector rank 1, keyword rank 2 → fused = 0.6/61 + 0.4/62
    //   item-B: vector rank 2, keyword rank 1 → fused = 0.6/62 + 0.4/61
    //   item-C: vector rank 3 only            → fused = 0.6/63
    //
    // Expected order: item-A > item-B > item-C (A ≈0.01629, B ≈0.01623,
    // C ≈0.0095). item-A and item-B appear equal at two decimal places but A wins
    // by a small numeric margin (see the derivation in the note below the score checks).
    @Test func hybridRecallTwoLaneFormulaConformance() {
        // Compute expected scores directly from the RRF formula.
        let rrfK: Float = 60
        let vw: Float   = 0.6
        let kw: Float   = 0.4

        let scoreA = vw / (rrfK + 1) + kw / (rrfK + 2)  // rank 1 vector, rank 2 keyword
        let scoreB = vw / (rrfK + 2) + kw / (rrfK + 1)  // rank 2 vector, rank 1 keyword
        let scoreC = vw / (rrfK + 3)                      // rank 3 vector only

        // Use Fusion directly with the same inputs HybridRecall would produce.
        let hits = Fusion.fuse(
            rankedLists: [
                .binaryDense: [
                    (itemID: "item-A", rank: 1),
                    (itemID: "item-B", rank: 2),
                    (itemID: "item-C", rank: 3)
                ],
                .sparse: [
                    (itemID: "item-B", rank: 1),
                    (itemID: "item-A", rank: 2)
                ]
            ],
            laneScores: [
                .binaryDense: ["item-A": 0, "item-B": 1, "item-C": 3],
                .sparse: ["item-B": 2.5, "item-A": 1.5]
            ],
            weights: [.binaryDense: vw, .sparse: kw],
            rrfK: rrfK
        )

        #expect(hits.count == 3)

        // Verify computed scores match the formula.
        let eps: Float = 1e-5
        let hitA = hits.first { $0.itemID == "item-A" }
        let hitB = hits.first { $0.itemID == "item-B" }
        let hitC = hits.first { $0.itemID == "item-C" }

        #expect(hitA != nil)
        #expect(hitB != nil)
        #expect(hitC != nil)
        #expect(abs((hitA?.fusedScore ?? 0) - scoreA) < eps, "item-A fused score matches formula")
        #expect(abs((hitB?.fusedScore ?? 0) - scoreB) < eps, "item-B fused score matches formula")
        #expect(abs((hitC?.fusedScore ?? 0) - scoreC) < eps, "item-C fused score matches formula")

        // Note: scoreA and scoreB are nearly equal when vw=0.6, kw=0.4, rrfK=60.
        // (0.6/61 + 0.4/62) vs (0.6/62 + 0.4/61)
        // = (0.6*62 + 0.4*61) / (61*62)  vs  (0.6*61 + 0.4*62) / (61*62)
        // numerators: 37.2+24.4=61.6 vs 36.6+24.8=61.4 → NOT equal; A wins by a small margin.
        // So the order is A > B > C.
        #expect(hits[0].itemID == "item-A", "item-A has highest fused score")
        #expect(hits[1].itemID == "item-B")
        #expect(hits[2].itemID == "item-C")
    }

    // ── 10. SQLite-backed HybridRecall integration (conformance) ──────
    //
    // Runs HybridRecall.recall end-to-end over SQLite-backed stores and
    // verifies:
    //   a) The top-ranked item is the one that scores best on BOTH vector
    //      proximity AND keyword match (alpha document + probe=0 engram).
    //   b) Results are ordered score DESC.
    //   c) vectorScore is non-nil for items that contributed a vector hit.
    //
    // SQLite-backed where persistence is involved (NOT InMemory).
    //
    // GlobalTestLock: HybridRecall.recall emits metrics; the lock prevents
    // concurrent telemetry tests from seeing spurious emissions in their
    // capturing sinks (same pattern as BundleStoreTests and CorpusTests).
    @Test func hybridRecallSQLiteBackedConformance() async throws {
        try await GlobalTestLock.shared.withSharedLock {

        let vectorStorage = try makeScratchStorage()
        let bundleStorage = try makeScratchStorage()

        try await vectorStorage.open(schema: VectorStore.schemaDeclaration)
        try await bundleStorage.open(schema: BundleStore.schemaDeclaration)
        try await bundleStorage.migrate(to: CorpusErasureStore.schemaDeclaration)
        // InvertedIndexStore estate tables live in the bundle storage (same
        // backend pattern as the production Corpus init, which migrates IIX
        // tables into its single Storage instance alongside the chunk tables).
        try await bundleStorage.migrate(to: InvertedIndexStore.schemaDeclaration)

        let vectorStore = try VectorStore.shared(for: vectorStorage)
        let bundleStore = BundleStore(storage: bundleStorage)
        let invertedIndex = try await InvertedIndexStore.openForStorage(storage: bundleStorage)
        try await invertedIndex.open()

        // Fixed reference date; passed as filedAt so Date() is not called inside engines.
        let now = Date(timeIntervalSinceReferenceDate: 1_000_000)

        // Build a deterministic corpus of three chunks.
        let texts = ["alpha document", "beta document", "gamma document"]
        var chunks: [Chunk] = []
        for (i, text) in texts.enumerated() {
            chunks.append(Chunk(
                sourceID: "src-1",
                startOffset: i * 100,
                length: text.count,
                text: text,
                hlc: HLC(physicalTime: Int64(i), logicalCount: 0, nodeID: 1)
            ))
        }
        try await bundleStore.insert(chunks, now: now)

        // Index each chunk into the durable InvertedIndexStore.
        for chunk in chunks {
            try await invertedIndex.index(
                itemID: chunk.id.uuidString,
                tokens: CorpusDefaultTokenizer().keywordTokens(chunk.text)
            )
        }

        // Seed VectorStore with Engrams: chunk 0 closest to probe, chunk 2 farthest.
        // Probe is all-zeros; distances are popcount(engram) = 1, 2, 3.
        let engrams: [Engram] = [
            Engram(block0: 0x1, block1: 0, block2: 0, block3: 0),
            Engram(block0: 0x3, block1: 0, block2: 0, block3: 0),
            Engram(block0: 0x7, block1: 0, block2: 0, block3: 0)
        ]
        for (chunk, eng) in zip(chunks, engrams) {
            try await vectorStore.addVector(
                itemID: chunk.id.uuidString,
                engram: eng,
                modelID: "test-model",
                modelVersion: "1.0",
                filedAt: now
            )
        }

        let probe = Engram(block0: 0, block1: 0, block2: 0, block3: 0)
        let results = try await HybridRecall.recall(
            probe: probe,
            query: "alpha",
            modelID: "test-model",
            limit: 3,
            vectorStore: vectorStore,
            invertedIndex: invertedIndex,
            bundleStore: bundleStore
        )

        // Three chunks indexed: expect three results.
        #expect(results.count == 3)
        // "alpha document" ranks first: it has the best vector proximity
        // (Hamming 1 vs probe) AND is the keyword hit for "alpha".
        #expect(results[0].chunk.text == "alpha document")
        // Results are score descending.
        #expect(results[0].score >= results[1].score)
        #expect(results[1].score >= results[2].score)
        // The top result should have a non-nil vectorScore (it contributed
        // a vector hit with distance 1).
        #expect(results[0].vectorScore != nil)
        } // end GlobalTestLock.withSharedLock
    }
}
