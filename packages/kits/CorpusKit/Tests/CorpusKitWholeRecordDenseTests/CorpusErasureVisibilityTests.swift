// CorpusErasureVisibilityTests.swift
//
// Past 150 lines: both suites use the file-private textS (it differs from
// CorpusKitTestSupport's public textS) and hitSources. Widening textS to internal would
// shadow the support one across this target and renaming it would change the tests, so
// the file stays whole under the small-files conversion's no-logic-change rule.
//
// Float-lane half of the S-251 visibility boundary.
// from the commit of an inbound erasure, the per-signal float nearest and
// farthest reads never return a chunk the erasure covers, before any cleanup
// has run. The keyword and recall halves are in
// CorpusKitTests/CorpusErasurePhaseBTests+RankingSurfaces.swift.
//
// Tests exercise `Corpus`, `floatNearest`, `floatFarthestPerSignal` and
// `CorpusKitSync.inboundStorage` without running derived-state cleanup.
//
// Devices are standalone Corpus estates on scratch SQLite files. The erasure
// reaches the receiver as the sender's stored row, through the inbound seam.
// Ingest emits corpuskit.* metrics, so the test holds GlobalTestLock.shared.

import CorpusKitTestSupport
import EngramLib
import Foundation
import PersistenceKit
import SynapseKit
import Testing

import CorpusKit
import CorpusKitWholeRecordDense

// sourceS, sourceT, textT, tIngest and tExpunge come from CorpusKitTestSupport; textS here differs from its textS.
private let textS = "Glaciers carve deep valleys through ancient granite and carry boulders."

/// A float provider whose vectors depend on the text's length, so distinct
/// chunks produce distinct float rows (the shape of the float-lane fixtures).
private struct FloatStubProvider: EmbeddingProvider, @unchecked Sendable {
    let modelID: String = "phase-b-float-stub-v1"
    let modelVersion: String = "1.0.0"

    func embed(_ text: String) async throws -> Engram { Engram.zero }

    func embedFloat(_ text: String) async throws -> [Float] {
        let base = Float(text.utf8.count % 8 + 1) / 8.0
        return Array(repeating: base, count: 384)
    }
}

/// A standalone Corpus with the float-capable model, over a scratch estate.
private func makeFloatCorpus() async throws -> (storage: any Storage, corpus: Corpus) {
    let storage = try makeScratchStorage()
    let corpus = try await Corpus(storage: storage, model: .randomIndexing(provider: FloatStubProvider()))
    return (storage, corpus)
}

/// The source ids a float outcome returns. The per-signal float lane aggregates
/// by source (`Corpus+FloatLane`: each hit's itemID is a sourceID).
private func hitSources(_ outcome: FloatLaneOutcome) -> Set<String> {
    guard case let .hits(hits) = outcome else { return [] }
    return Set(hits.map { $0.itemID })
}

@Suite("CorpusErasurePhaseBVisibility", .serialized, .scratchDirectory)
struct CorpusErasurePhaseBVisibilityTests {

    /// After an inbound erasure of S (the seam alone, no cleanup run), the
    /// per-signal float nearest and farthest reads return no hit for S.
    @Test func s251FloatNearestAndFarthestDropCoveredChunksAfterInboundErasure() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let receiver = try await makeFloatCorpus()
            try await receiver.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await receiver.corpus.ingest(textT, sourceID: sourceT, now: tIngest)

            let nearestBefore = await receiver.corpus.floatNearest(query: "glaciers", limit: 50)
            try #require(hitSources(nearestBefore).contains(sourceS),
                         "precondition: S is float-ranked before the erasure, got \(hitSources(nearestBefore))")

            let sender = try await makeFloatCorpus()
            try await sender.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await sender.corpus.expunge(sourceID: sourceS, now: tExpunge)
            let erasures = try await sender.storage.rowStore.query(
                table: CorpusErasureStore.tableName, where: nil, orderBy: [], limit: nil, offset: nil)
            let seam = CorpusKitSync.inboundStorage(wrapping: receiver.storage)
            for row in erasures {
                _ = try await seam.rowStore.upsertSync(
                    table: CorpusErasureStore.tableName, values: row.values, conflictColumns: ["id"])
            }

            let nearestAfter = await receiver.corpus.floatNearest(query: "glaciers", limit: 50)
            #expect(!hitSources(nearestAfter).contains(sourceS),
                    "a covered S chunk is still float-nearest after the erasure")
            let farthest = await receiver.corpus.floatFarthestPerSignal(query: "glaciers", limit: 50)
            for signal in farthest {
                #expect(!hitSources(signal.outcome).contains(sourceS),
                        "a covered S chunk is still float-farthest (\(signal.modelID)) after the erasure")
            }
        }
    }
}

// MARK: - S-251 pre-limit: covered candidates must not starve a valid hit

/// A float provider whose vectors point along (1, length / 100). The cosine between two texts
/// falls as their lengths part, so the float lane has a real order across chunks.
private struct ShapedFloatProvider: EmbeddingProvider, @unchecked Sendable {
    let modelID: String = "phase-b-shaped-float-v1"
    let modelVersion: String = "1.0.0"

    func embed(_ text: String) async throws -> Engram { Engram.zero }

    func embedFloat(_ text: String) async throws -> [Float] {
        var vector = [Float](repeating: 0, count: 384)
        vector[0] = 1
        vector[1] = Float(text.utf8.count) / 100
        return vector
    }
}

/// A receiver holding one S chunk per text in `covered` and one valid T chunk, after an inbound
/// erasure of S from a sender. The seam alone runs; no cleanup runs.
private func receiverAfterInboundErasure(covered: [String]) async throws -> Corpus {
    let receiverStorage = try makeScratchStorage()
    let receiver = try await Corpus(storage: receiverStorage, model: .randomIndexing(provider: ShapedFloatProvider()))
    for text in covered {
        try await receiver.ingest(text, sourceID: sourceS, now: tIngest)
    }
    try await receiver.ingest(textT, sourceID: sourceT, now: tIngest)

    let senderStorage = try makeScratchStorage()
    let sender = try await Corpus(storage: senderStorage, model: .randomIndexing(provider: ShapedFloatProvider()))
    try await sender.ingest(textS, sourceID: sourceS, now: tIngest)
    try await sender.expunge(sourceID: sourceS, now: tExpunge)
    let erasures = try await senderStorage.rowStore.query(
        table: CorpusErasureStore.tableName, where: nil, orderBy: [], limit: nil, offset: nil)
    let seam = CorpusKitSync.inboundStorage(wrapping: receiverStorage)
    for row in erasures {
        _ = try await seam.rowStore.upsertSync(
            table: CorpusErasureStore.tableName, values: row.values, conflictColumns: ["id"])
    }
    return receiver
}

@Suite("CorpusErasurePhaseBPrelimit", .serialized, .scratchDirectory)
struct CorpusErasurePhaseBPrelimitTests {

    /// Eighty covered S chunks at cosine near 1 to the query "glaciers" fill the nearest
    /// lane's candidate window. The float lane must drop them before the cut of three, so the
    /// valid T chunk, which is the next nearest, is still returned. No covered S hit appears.
    @Test func s251FloatNearestPrelimitKeepsTheValidUnaffectedHit() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            // Each text is 8 or 9 characters: a cosine near 1 to the 8-character query.
            let covered = (0..<80).map { "glacier\($0)" }
            let receiver = try await receiverAfterInboundErasure(covered: covered)

            let nearest = await receiver.floatNearest(query: "glaciers", limit: 3)
            #expect(!hitSources(nearest).contains(sourceS),
                    "a covered S chunk is float-nearest after the erasure")
            #expect(hitSources(nearest).contains(sourceT),
                    "the valid T chunk is starved out of the nearest candidates by covered chunks")
        }
    }

    /// Eighty covered S chunks at cosine near 0.4 to the query are the least similar. The
    /// farthest lane must drop them before the cut of three, so the valid T chunk, the next least
    /// similar of the remaining sources, is still returned for every float signal.
    @Test func s251FloatFarthestPrelimitKeepsTheValidUnaffectedHit() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            // Each text is 301 or 302 characters: a cosine near 0.4 to the 8-character query.
            let covered = (0..<80).map { String(repeating: "f", count: 300) + "\($0)" }
            let receiver = try await receiverAfterInboundErasure(covered: covered)

            let farthest = await receiver.floatFarthestPerSignal(query: "glaciers", limit: 3)
            #expect(!farthest.isEmpty, "no float signal answered the farthest read")
            for signal in farthest {
                #expect(!hitSources(signal.outcome).contains(sourceS),
                        "a covered S chunk is float-farthest (\(signal.modelID)) after the erasure")
                #expect(hitSources(signal.outcome).contains(sourceT),
                        "the valid T chunk is starved out of the farthest candidates (\(signal.modelID))")
            }
        }
    }
}
