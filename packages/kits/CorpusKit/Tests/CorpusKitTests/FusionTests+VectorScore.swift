// FusionTests: vector score tests. The suite and its traits are declared in FusionTests.swift.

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
    // ── 11. W2: duplicate itemID in a lane is deduped (best-rank wins) ──────────
    //
    // A lane list containing the same itemID twice must produce the same
    // fused score as a deduplicated list containing it once. The second
    // occurrence must NOT double-count the RRF contribution.
    @Test func duplicateItemInLaneDeduplicatesToFirstOccurrence() {
        // Lane with item-x appearing twice: rank 1 and rank 2.
        // The deduped version has item-x at rank 1 only.
        let withDuplicate = Fusion.fuse(
            rankedLists: [
                .sparse: [
                    (itemID: "item-x", rank: 1),
                    (itemID: "item-x", rank: 2)   // duplicate; must be ignored
                ]
            ],
            weights: [.sparse: 1.0],
            rrfK: 60
        )
        let withoutDuplicate = Fusion.fuse(
            rankedLists: [
                .sparse: [
                    (itemID: "item-x", rank: 1)
                ]
            ],
            weights: [.sparse: 1.0],
            rrfK: 60
        )

        #expect(withDuplicate.count == 1, "item-x deduped to one result")
        #expect(withoutDuplicate.count == 1)

        let scoreWithDup    = withDuplicate[0].fusedScore
        let scoreWithoutDup = withoutDuplicate[0].fusedScore
        let eps: Float = 1e-6
        // Scores must be identical: the duplicate contributes nothing extra.
        #expect(abs(scoreWithDup - scoreWithoutDup) < eps,
            "fused score with duplicate must equal score without duplicate")
    }

    // ── 12. W3: distance-0 vectorScore is non-nil and maximum ──────────────────
    //
    // When the probe Engram is identical to a stored engram (Hamming distance 0),
    // the raw vector lane score is 0.0 (lowest distance = best match). The
    // HybridRecall.recall path must expose vectorScore = non-nil for that hit.
    // A distance of 0 must map to a non-nil vectorScore, not to nil.
    @Test func distanceZeroProbducesNonNilVectorScore() async throws {
        try await GlobalTestLock.shared.withSharedLock {

        let vectorStorage = try makeScratchStorage()
        let bundleStorage = try makeScratchStorage()

        try await vectorStorage.open(schema: VectorStore.schemaDeclaration)
        try await bundleStorage.open(schema: BundleStore.schemaDeclaration)
        try await bundleStorage.migrate(to: CorpusErasureStore.schemaDeclaration)
        try await bundleStorage.migrate(to: InvertedIndexStore.schemaDeclaration)

        let vectorStore = try VectorStore.shared(for: vectorStorage)
        let bundleStore = BundleStore(storage: bundleStorage)
        let invertedIndex = try await InvertedIndexStore.openForStorage(storage: bundleStorage)
        try await invertedIndex.open()

        let now = Date(timeIntervalSinceReferenceDate: 2_000_000)

        // Build a single chunk.
        let chunk = Chunk(
            sourceID: "src-distance0",
            startOffset: 0,
            length: 14,
            text: "distance zero",
            hlc: HLC(physicalTime: 0, logicalCount: 0, nodeID: 1)
        )
        try await bundleStore.insert([chunk], now: now)

        try await invertedIndex.index(
            itemID: chunk.id.uuidString,
            tokens: CorpusDefaultTokenizer().keywordTokens(chunk.text)
        )

        // Store the engram and use the IDENTICAL engram as the probe.
        // Hamming distance = 0 → raw vectorScore = 0.0 (minimum distance).
        let storedEngram = Engram(block0: 0xCAFE_BABE, block1: 0, block2: 0, block3: 0)
        try await vectorStore.addVector(
            itemID: chunk.id.uuidString,
            engram: storedEngram,
            modelID: "test-model",
            modelVersion: "1.0",
            filedAt: now
        )

        let probe = storedEngram   // identical probe → distance 0

        let results = try await HybridRecall.recall(
            probe: probe,
            query: "distance zero",
            modelID: "test-model",
            limit: 5,
            vectorStore: vectorStore,
            invertedIndex: invertedIndex,
            bundleStore: bundleStore
        )

        #expect(results.count == 1, "one chunk in corpus, one result expected")
        let top = results[0]
        // vectorScore must be non-nil: the probe matched this item via the
        // vector lane (distance 0 is the best possible match, not a miss).
        #expect(top.vectorScore != nil,
            "distance-0 match must produce non-nil vectorScore, got nil")
        // The raw score for distance 0 is 0.0; confirm it's exactly that.
        if let vs = top.vectorScore {
            #expect(abs(vs) < 1e-6,
                "distance-0 raw vectorScore must be 0.0, got \(vs)")
        }
        } // end GlobalTestLock.withSharedLock
    }
}
