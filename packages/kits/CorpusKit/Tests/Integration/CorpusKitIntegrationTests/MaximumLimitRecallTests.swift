import Foundation
import Testing
@testable import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import SynapseKit

private let instant = Date(timeIntervalSince1970: 1_700_000_000)
private let modelID = "maximum-limit-fixture"
private let texts = ["alpha", "beta", "gamma"]
private let chunkIDs = [
    UUID(uuidString: "00000000-0000-4000-8000-000000000001")!,
    UUID(uuidString: "00000000-0000-4000-8000-000000000002")!,
    UUID(uuidString: "00000000-0000-4000-8000-000000000003")!,
]

/// Only the encoder is controlled: storage, indexing, candidate selection, fusion and
/// hydration are the real units. Literal directions give distances 0/1/2 (binary)
/// and cosine similarities 1/0/-1 (float), independent of a trained model.
private struct FixtureProvider: EmbeddingProvider, Sendable {
    let modelID = "maximum-limit-fixture"
    let modelVersion = "1.0"

    func embed(_ text: String) async throws -> Engram {
        switch text {
        case "alpha": Engram(block0: 0, block1: 0, block2: 0, block3: 0)
        case "beta": Engram(block0: 1, block1: 0, block2: 0, block3: 0)
        case "gamma": Engram(block0: 3, block1: 0, block2: 0, block3: 0)
        default: throw SynapseKitError.embeddingFailed("unexpected fixture text: \(text)")
        }
    }

    func embedFloat(_ text: String) async throws -> [Float] {
        switch text {
        case "alpha": [1, 0]
        case "beta": [0, 1]
        case "gamma": [-1, 0]
        default: throw SynapseKitError.embeddingFailed("unexpected fixture text: \(text)")
        }
    }
}

private func storage() -> InMemoryStorage {
    InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
}

private func engine(population: Int) async throws -> CorpusContentEngine {
    let result = try await CorpusContentEngine(
        standaloneOn: storage(), models: [.randomIndexing(provider: FixtureProvider())])
    for text in texts.prefix(population) {
        try await result.ingest(text, contentID: text, now: instant)
    }
    return result
}

@Suite("Maximum-limit recall composition")
struct MaximumLimitRecallTests {
    /// HybridRecall + durable index/bundles + VectorStore, with both brute force
    /// and the existing threshold override forcing MIH on a small population.
    @Test(arguments: [0, 1, 3])
    func hybridRecallMaximumLimitJoinsMIHAndHydration(population: Int) async throws {
        for threshold in [UInt32(1), UInt32.max] {
            let db = storage()
            try await db.open(schema: VectorStore.schemaDeclaration)
            try await db.migrate(to: BundleStore.schemaDeclaration)
            try await db.migrate(to: CorpusErasureStore.schemaDeclaration)
            try await db.migrate(to: InvertedIndexStore.schemaDeclaration)
            let vectors = VectorStore(storage: db, mihThreshold: threshold)
            let bundles = BundleStore(storage: db)
            let index = try await InvertedIndexStore.openForStorage(storage: db)
            try await index.open()
            for offset in 0..<population {
                let text = texts[offset]
                let chunk = Chunk(id: chunkIDs[offset], sourceID: text, startOffset: 0,
                                  length: text.count, text: text,
                                  hlc: HLC(physicalTime: 1_000, logicalCount: 0, nodeID: 1))
                try await bundles.insert([chunk], now: instant)
                try await index.index(itemID: chunk.id.uuidString,
                                      tokens: CorpusDefaultTokenizer().keywordTokens(text))
                let binary = try await FixtureProvider().embed(text)
                try await vectors.addVector(itemID: chunk.id.uuidString,
                                            engram: binary,
                                            modelID: modelID, modelVersion: "1.0", filedAt: instant)
            }
            for limit in [0, 1, Int.max / 4 + 1, Int.max] {
                let hits = try await HybridRecall.recall(
                    probe: Engram.zero, query: "alpha", modelID: modelID, limit: limit,
                    vectorStore: vectors, invertedIndex: index, bundleStore: bundles)
                let count = limit == 0 ? 0 : limit == 1 ? min(population, 1) : population
                #expect(hits.map(\.chunk.id) == Array(chunkIDs.prefix(count)))
                #expect(hits.map(\.chunk.text) == Array(texts.prefix(count)))
                #expect(hits.map(\.vectorScore) == Array([Float?(0), Float?(1), Float?(2)].prefix(count)))
                if count > 0 { #expect(try #require(hits.first?.keywordScore) > 0) }
            }
            await db.close()
        }
    }

    /// Canonical ingest + binary/BM25 selection + RRF must return canonical IDs,
    /// not fail during the saturated overfetch or reserve an integer-max buffer.
    @Test(arguments: [0, 1, 3])
    func contentRecallMaximumLimitJoinsCanonicalIndexAndVectorStore(population: Int) async throws {
        let subject = try await engine(population: population)
        for limit in [0, 1, Int.max / 4 + 1, Int.max] {
            let hits = try await subject.recall("alpha", limit: limit, now: instant)
            let count = limit == 0 ? 0 : limit == 1 ? min(population, 1) : population
            #expect(hits.map(\.id) == Array(texts.prefix(count)))
        }
    }

    /// Float dispatch is separate from binary MIH. These outcomes join canonical
    /// ingest to the actual float store and cover both nearest and farthest cuts.
    @Test(arguments: [0, 1, 3])
    func floatRecallMaximumLimitJoinsCanonicalIndexAndFloatStore(population: Int) async throws {
        let subject = try await engine(population: population)
        for limit in [1, Int.max / 4 + 1, Int.max] {
            let nearest = await subject.floatNearestPerSignal(query: "alpha", limit: limit)
            let farthest = await subject.floatFarthestPerSignal(query: "alpha", limit: limit)
            #expect(nearest.map(\.modelID) == [modelID])
            #expect(farthest.map(\.modelID) == [modelID])
            let near = try #require(nearest.first).outcome
            let far = try #require(farthest.first).outcome
            if population == 0 {
                guard case .unavailableNoFloatRows = near,
                      case .unavailableNoFloatRows = far else {
                    Issue.record("empty indexed population must report no float rows")
                    return
                }
            } else {
                guard case .hits(let nearHits) = near, case .hits(let farHits) = far else {
                    Issue.record("indexed float population must produce hits, not dark/store-error outcomes")
                    return
                }
                let count = limit == 1 ? 1 : population
                #expect(nearHits.map(\.itemID) == Array(texts.prefix(population).prefix(count)))
                #expect(farHits.map(\.itemID) == Array(texts.prefix(population).reversed().prefix(count)))
                #expect(nearHits.map(\.similarity) == Array([Float(1), 0, -1].prefix(population).prefix(count)))
                #expect(farHits.map(\.similarity) == Array([Float(1), 0, -1].prefix(population).reversed().prefix(count)))
            }
        }
    }
}
