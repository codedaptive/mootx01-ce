// CorpusErasureDirectRecallTests.swift
//
// Direct HybridRecall gates for S-251: the vector lane's candidate
// window is max(limit * 4, 32), saturating at Int.max, and a covered chunk must not use up that
// window; a failed keyword read must throw, not return a partial result. The estate is built with the public routes the
// FusionTests fixtures use: VectorStore.shared, BundleStore, InvertedIndexStore and HybridRecall.recall.

import CorpusKitTestSupport
import EngramLib
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import SynapseKit
import Testing

@testable import CorpusKit

/// The direct-recall stores over one scratch estate for the bundle and the inverted index.
private struct DirectEstate {
    let vectorStore: VectorStore
    let bundleStore: BundleStore
    let invertedIndex: InvertedIndexStore
}

/// Indexes `coveredCount` chunks of source S and one valid chunk of source T. The covered chunks
/// sit at Hamming distance 1 from the zero probe and the valid chunk at distance 5, so the vector
/// lane's nearest candidates are all covered. Each chunk is indexed for the keyword lane. The
/// inverted index is opened before this returns, so a read fault armed afterwards hits the first
/// uncached load.
private func indexEstate(bundleStorage: any Storage, coveredCount: Int) async throws -> DirectEstate {
    let vectorStorage = try makeScratchStorage()
    try await vectorStorage.open(schema: VectorStore.schemaDeclaration)
    try await bundleStorage.open(schema: BundleStore.schemaDeclaration)
    try await bundleStorage.migrate(to: CorpusErasureStore.schemaDeclaration)
    try await bundleStorage.migrate(to: InvertedIndexStore.schemaDeclaration)

    let estate = DirectEstate(
        vectorStore: try VectorStore.shared(for: vectorStorage),
        bundleStore: BundleStore(storage: bundleStorage),
        invertedIndex: try await InvertedIndexStore.openForStorage(storage: bundleStorage))
    try await estate.invertedIndex.open()

    let now = Date(timeIntervalSinceReferenceDate: 3_000_000)
    var chunks: [Chunk] = []
    var engrams: [Engram] = []
    for i in 0..<coveredCount {
        let text = "glacier \(i)"
        chunks.append(Chunk(
            sourceID: "source-S",
            startOffset: 0,
            length: text.count,
            text: text,
            hlc: HLC(physicalTime: Int64(1_000 + i), logicalCount: 0, nodeID: 1)))
        engrams.append(Engram(block0: 0x1, block1: 0, block2: 0, block3: 0))
    }
    let validText = "orchard growers prune apple trees"
    let valid = Chunk(
        sourceID: "source-T",
        startOffset: 0,
        length: validText.count,
        text: validText,
        hlc: HLC(physicalTime: 5_000, logicalCount: 0, nodeID: 1))
    chunks.append(valid)
    engrams.append(Engram(block0: 0x1F, block1: 0, block2: 0, block3: 0))

    try await estate.bundleStore.insert(chunks, now: now)
    for chunk in chunks {
        try await estate.invertedIndex.index(
            itemID: chunk.id.uuidString,
            tokens: CorpusDefaultTokenizer().keywordTokens(chunk.text))
    }
    for (chunk, engram) in zip(chunks, engrams) {
        try await estate.vectorStore.addVector(
            itemID: chunk.id.uuidString,
            engram: engram,
            modelID: "test-model",
            modelVersion: "1.0",
            filedAt: now)
    }
    return estate
}

@Suite("CorpusErasureDirectRecall", .serialized, .scratchDirectory)
struct CorpusErasureDirectRecallTests {

    /// Thirty-three covered S chunks, scrubbed as an erasure leaves them, are nearer the probe than
    /// the valid T chunk. A query that matches only the keyword postings of S leaves T out of the
    /// keyword lane, so T can reach the result only through the vector lane. Direct HybridRecall
    /// must drop the covered chunks before the candidate cut: no covered hit is returned, and T is
    /// present. A candidate window filled by covered chunks starves T out.
    @Test func s251DirectHybridPrelimitKeepsTheValidUnaffectedHit() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let bundleStorage = try makeScratchStorage()
            let estate = try await indexEstate(bundleStorage: bundleStorage, coveredCount: 33)
            // Cover through the 33rd S chunk, leaving both candidate indexes populated.
            _ = try await estate.bundleStore.scrubText(
                sourceID: "source-S", coveredBy: HLC(physicalTime: 1_032, logicalCount: 0, nodeID: 1))

            let results = try await HybridRecall.recall(
                probe: Engram(block0: 0, block1: 0, block2: 0, block3: 0),
                query: "glacier",
                modelID: "test-model",
                limit: 3,
                vectorStore: estate.vectorStore,
                invertedIndex: estate.invertedIndex,
                bundleStore: estate.bundleStore)

            let covered = results.filter { $0.chunk.sourceID == "source-S" }
            #expect(covered.isEmpty, "direct HybridRecall returned \(covered.count) covered S chunks")
            #expect(results.contains { $0.chunk.sourceID == "source-T" },
                    "the valid T chunk is starved out of the candidate window by covered chunks")
        }
    }

    /// The fault-injection precondition requires an actual store read. The first uncached
    /// load of the keyword lane reads `iix_termfreqs`. That read fails
    /// (the fault is armed after the index is opened, so the cache is still cold). HybridRecall
    /// must throw. A partial result, or a result from the vector lane alone, is a failure.
    @Test func s251DirectHybridKeywordReadFaultIsAnError() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            // Disk-backed residency: the default ram-resident open loads the term frequencies
            // before any fault could be armed, so the first load would never reach the store.
            let url = TestScratch.directory.appendingPathComponent("corpuskit-direct-fault-\(UUID().uuidString).sqlite3")
            let base = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(),
                backend: .sqlite(url: url, busyTimeout: 5.0),
                residencyHint: .diskBacked))
            let faulty = CorpusErasureFaultStorage(wrapping: base)
            let estate = try await indexEstate(bundleStorage: faulty, coveredCount: 1)
            faulty.arm(table: "iix_termfreqs")

            var thrown: (any Error)?
            var returned: [ScoredChunk] = []
            do {
                returned = try await HybridRecall.recall(
                    probe: Engram(block0: 0, block1: 0, block2: 0, block3: 0),
                    query: "glacier",
                    modelID: "test-model",
                    limit: 3,
                    vectorStore: estate.vectorStore,
                    invertedIndex: estate.invertedIndex,
                    bundleStore: estate.bundleStore)
            } catch {
                thrown = error
            }
            try #require(faulty.faultCount >= 1, "precondition: the injected read on iix_termfreqs never fired")
            #expect(thrown != nil, "a failed keyword read returned \(returned.count) results instead of throwing")
        }
    }
}
