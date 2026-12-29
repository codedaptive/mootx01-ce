// FloatSimilarityEmbeddedTests.swift
//
// RECALL-PLAN-01 verb B (CORPUSKIT_INTERFACE 2.25.0): the dense back-fill
// read takes the query embedding the recall already made and reads the stored
// payloads through one batched SynapseKit call per signal; the nearest lane
// can reuse the same embedding.
//
// INTELLECTUS LOCK: every test that indexes content holds GlobalTestLock.

import CorpusKitTestSupport
import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import CorpusKit
@testable import CorpusKitWholeRecordDense
import CorpusKitProviders
import SynapseKit
import EngramLib

@Suite("CorpusContentEngine embedded-query float reads (verb B)", .serialized, .scratchDirectory)
struct FloatSimilarityEmbeddedTests {

    /// The embedded form returns, signal for signal and id for id, what the
    /// string form returns; an id with no stored row is absent from both.
    @Test func embeddedSimilarityEqualsTheStringForm() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let engine = try await Self.makeTwoSignalEngine()
            let ids = ["doc0", "doc1", "doc2", "doc3", "doc4", "never-indexed"]
            let viaText = await engine.floatSimilarityPerSignal(query: "alpha", contentIDs: ids)
            let vectors = await engine.embedQueryPerSignal("alpha")
            let viaVectors = await engine.floatSimilarityPerSignal(queryVectors: vectors, contentIDs: ids)
            #expect(viaText.map(\.modelID) == ["test-spread-a", "test-spread-b"])
            #expect(viaVectors.map(\.modelID) == viaText.map(\.modelID))
            for (a, b) in zip(viaText, viaVectors) {
                #expect(a.similarities == b.similarities, "\(a.modelID): the two forms agree")
                #expect(a.similarities.count == 5, "\(a.modelID): every indexed id is scored")
                #expect(a.similarities["never-indexed"] == nil, "an id with no row is absent")
            }
        }
    }

    /// `embedQueryPerSignal` holds one vector per held signal, the provider's
    /// own embedding; an empty query embeds nothing.
    @Test func embedQueryPerSignalHoldsEachSignalsVector() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let engine = try await Self.makeTwoSignalEngine()
            let vectors = await engine.embedQueryPerSignal("alpha")
            let direct = try await SpreadEmbeddingProvider(modelID: "test-spread-a").embedFloat("alpha")
            #expect(Set(vectors.keys) == ["test-spread-a", "test-spread-b"])
            #expect(vectors["test-spread-a"] == direct)
            #expect(await engine.embedQueryPerSignal("").isEmpty)
        }
    }

    /// A signal the embedding map does not name scores nothing.
    @Test func aSignalWithoutAnEmbeddingScoresNothing() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let engine = try await Self.makeTwoSignalEngine()
            var vectors = await engine.embedQueryPerSignal("alpha")
            vectors["test-spread-b"] = nil
            let result = await engine.floatSimilarityPerSignal(queryVectors: vectors, contentIDs: ["doc0", "doc1"])
            #expect(result.first { $0.modelID == "test-spread-a" }?.similarities.count == 2)
            #expect(result.first { $0.modelID == "test-spread-b" }?.similarities.isEmpty == true)
        }
    }

    /// The nearest lane with the embeddings handed in returns the outcomes
    /// and discrimination signals of the lane that embeds the query itself.
    @Test func embeddedNearestEqualsTheTextNearest() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let engine = try await Self.makeTwoSignalEngine()
            let vectors = await engine.embedQueryPerSignal("alpha beta")
            let viaText = await engine.floatNearestPerSignalWithDiscrimination(query: "alpha beta", limit: 3)
            let viaVectors = await engine.floatNearestPerSignalWithDiscrimination(
                query: "alpha beta", queryVectors: vectors, limit: 3)
            #expect(viaText.count == 2 && viaVectors.count == 2)
            for (a, b) in zip(viaText, viaVectors) {
                #expect(a.modelID == b.modelID)
                guard case .hits(let ha) = a.outcome, case .hits(let hb) = b.outcome else {
                    Issue.record("\(a.modelID): expected hits from both forms, got \(a.outcome) / \(b.outcome)")
                    continue
                }
                #expect(ha.map { $0.itemID } == hb.map { $0.itemID })
                #expect(ha.map { $0.similarity } == hb.map { $0.similarity })
                #expect(a.discrimination?.relativeSpread == b.discrimination?.relativeSpread)
            }
        }
    }

    /// A slot whose own embedding is empty reports the same dark outcome
    /// whether or not the caller passed embeddings for the other slots.
    @Test func aDarkSlotStaysDarkUnderTheEmbeddedForm() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            let config = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
            let store = CorpusDocumentStore(storage: storage)
            let engine = try await CorpusContentEngine(
                storage: storage, configuration: config, source: store,
                models: [.randomIndexing(provider: EmptyEmbeddingProvider())])
            _ = try await store.put("alpha", id: "doc0", now: Self.embeddedNow)
            try await engine.indexContent(id: "doc0", now: Self.embeddedNow)
            let vectors = await engine.embedQueryPerSignal("alpha")
            #expect(vectors.isEmpty, "an empty embedding is absent from the map")
            let viaVectors = await engine.floatNearestPerSignalWithDiscrimination(
                query: "alpha", queryVectors: vectors, limit: 3)
            guard case .unavailableProviderOptOut = viaVectors.first?.outcome else {
                Issue.record("expected the dark provider outcome, got \(String(describing: viaVectors.first?.outcome))")
                return
            }
        }
    }
}
