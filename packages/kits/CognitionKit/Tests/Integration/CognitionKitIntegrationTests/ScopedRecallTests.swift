// Gate for the scoped-recall recipe's fact-match route (COGNITIONKIT_SPEC § 4.8,
// Scoped recall), on a live GeniusLocusKit estate.
//
// Second fixture: a memory shares no word with the cue, is no fact's
// source and has no tunnel; it enters the scope only because
// `memoriesForFacts` finds it stating a seed fact, and comes back tagged
// `fact-match`. The Rust twin is
// `rust/tests/integration/scoped_recall/seed_fact_memories.rs`.
//
// The first fixture and the tunnelled-history test run on the read fake in
// the unit target's `Tests/CognitionKitTests/ScopedRecallTests.swift`.
// `ScopedRecallTests+NoCorpus.swift`: an estate with no Corpus gets its scope
// from the fact path only, as its fixture has no tunnel (Rust twin
// `rust/tests/integration/scoped_recall/no_corpus_scope.rs`).
// Over 150 lines: one fixture's live-estate setup and its encoder; the small-files rule starts a new test file past 300 lines.

import Testing
import Foundation
import CorpusKit
import EngramLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import SynapseKit
@testable import CognitionKit
@testable import GeniusLocusKit

/// Fixed index and capture-order anchor; offsets preserve each fixture's filing order.
private let t0 = Date(timeIntervalSince1970: 1_700_000_000)

/// Zero-vector provider: the lexical lanes are the signal under test.
private struct FlatProvider: EmbeddingProvider, @unchecked Sendable {
    let modelID = "flat-v1"
    let modelVersion = "1.0.0"
    func embed(_ text: String) async throws -> Engram { Engram.zero }
    func embedFloat(_ text: String) async throws -> [Float] { [Float](repeating: 0, count: 384) }
}

@Suite("Scoped recall")
struct ScopedRecallTests {
    /// Deterministic 4-dim span encoder. Each keyword family owns an axis
    /// (`kayak` 0, `bruno`/`petrov` 2, `email` 3); a text with none of them
    /// points along axis 1. The vector is L2-normalised, as a real encoder's
    /// is: unnormalised, the cue hit [0, 0, 1, 1] would score 1.0 against
    /// the fact's subject half, tying the target's 1.0 against the body
    /// half, and the tie would fall to the random drawer ids. The window is
    /// wider than any fixture text, so every drawer is exactly one span.
    struct KeywordEncoder: SpanEncoder {
        let spec = EncoderModelSpec(
            modelID: "stub-scoped-encoder-w64", modelVersion: "v1", dim: 4,
            queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: "stub",
            windowWords: 64, overlapDivisor: 2, maxSpans: 4, maxSequence: 256)
        static func vector(_ text: String) -> [Float] {
            let t = text.lowercased()
            var v: [Float] = [0, 0, 0, 0]
            if t.contains("kayak") { v[0] = 1 }
            if t.contains("bruno") || t.contains("petrov") { v[2] = 1 }
            if t.contains("email") { v[3] = 1 }
            if v == [0, 0, 0, 0] { v[1] = 1 }
            let norm = v.reduce(0) { $0 + $1 * $1 }.squareRoot()
            return v.map { $0 / norm }
        }
        func encodeQuery(_ text: String) async throws -> [Float] { Self.vector(text) }
        func encodeSpans(_ spans: [String]) async throws -> [[Float]] { spans.map(Self.vector) }
    }

    @Test("a memory stating a seed fact enters the scope only through memoriesForFacts, tagged fact-match")
    func factMatchIsItsOwnRoute() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        guard case .new(let newDatabase) = try await EstateDatabaseClassifier.classify(storage: storage) else {
            Issue.record("fresh InMemory storage did not classify as new")
            return
        }
        let handle = try await kit.provision(
            newDatabase: newDatabase,
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "scoped-recall-fact-match"),
            params: EstateProvisionParams(
                estateName: "Scoped Recall Fact Match Estate", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10,
                frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: t0)
        defer { Task { try? await kit.close(handle) } }
        // GLK's vector lane gets its own store, so the corpus engine's zero vectors in the
        // estate storage's shared store never reach the cue recall (as Rust rust/tests/integration/scoped_recall/seed_fact_memories.rs does).
        let vectorStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vectorStorage.migrate(to: VectorStore.schemaDeclaration)
        await kit.registerVectorStore(VectorStore(storage: vectorStorage), for: handle)
        await kit.registerSpanEncoder(KeywordEncoder(), for: handle)
        let estate = try await LocusKit.Estate.open(
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "scoped-recall-fact-match"),
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: t0)
        let corpus = try await CorpusKit.CorpusContentEngine(
            storage: storage,
            configuration: CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent),
            source: LocusDrawerCorpusContentSource(estate: estate),
            models: [.lsa(provider: FlatProvider())])

        func capture(_ content: String, now: Date) async throws -> LocusKit.Drawer {
            let frame = CaptureFrame(
                content: content, channel: .typed, room: "r",
                latticeAnchor: .udc("000"), addedBy: "scoped-recall-tests",
                embeddingModelID: "test-model-v1", wing: "w")
            let d = try await kit.capture(handle, frame, now: now)
            try await corpus.indexContent(id: d.id, now: t0)
            return d
        }
        // The cue hit, and the source of the seed fact: [0, 0, 1, 1]
        // normalised, cosine 0.707 with the fact's subject half.
        let hit = try await capture("Bruno Petrov said the aunt email address is aunt@example.com", now: t0)
        // The target: no cue word, no tunnel, no fact names it as source.
        // It says what the fact's body says: [1, 0, 0, 0], cosine 1 with the
        // body half, so it is the fact's best memory.
        let target = try await capture("the red paddle kayak rests in the boathouse by the lake", now: t0.addingTimeInterval(1))
        // An outsider: [0, 1, 0, 0], cosine 0 with both halves.
        let outsider = try await capture("grocery list with milk bread and eggs for saturday", now: t0.addingTimeInterval(2))
        // The seed fact: subject half "Bruno Petrov" [0, 0, 1, 0], body half
        // "keeps a kayak" [1, 0, 0, 0]. Filed with the encoder registered, so
        // its two rows are written inline.
        let fact = try await kit.captureKGFact(
            handle, subject: "Bruno Petrov", predicate: "keeps", object: "a kayak",
            sourceDrawerID: hit.id, addedBy: "scoped-recall-tests", now: t0)
        // Pay the drawers' span debt so memoriesForFact can read them.
        var batches = 0
        while batches < 8, try await kit.runSpanEncodeBatch(handle: handle, now: t0) > 0 { batches += 1 }
        #expect(batches < 8, "the span debt drains")
        try await kit.registerCorpus(corpus, for: handle)

        // The recipe's instant, after every capture (the Rust twin's NOW + 10).
        let recallAt = t0.addingTimeInterval(10)
        // The only route is the fact match. The target is not a cue hit ...
        let cueHits = try await kit.recall(handle, GLKRecallRequest(
            frame: LocusKit.RecallFrame(
                filterChain: [.unconfirmed], hydrationLevel: .bitmapOnly,
                limit: ScopedRecall.defaultScopeHits, ordering: .byEventTimeDesc),
            mode: .corpusOnly, scoring: .raw, limit: ScopedRecall.defaultScopeHits,
            fallback: .allowDegraded, queryText: "Bruno Petrov", origin: .internal,
            subSpanScoring: .off), now: recallAt)
        let cueHitIDs = Set(cueHits.hits.map(\.id))
        #expect(cueHitIDs.contains(hit.id))
        #expect(!cueHitIDs.contains(target.id), "the target shares no word with the cue")
        // ... is no seed fact's source ...
        let seeds = try await kit.factsNearest(handle, probe: .text("Bruno Petrov"), limit: 10).map(\.sourceDrawerID)
            + (try await kit.factsMatchingText(handle, text: "Bruno Petrov", limit: 10)).map(\.sourceDrawerID)
        #expect(!seeds.isEmpty && seeds.allSatisfy { $0 == hit.id })
        // ... and has no tunnel.
        #expect(try await kit.activeTunnels(in: handle, from: target.id).isEmpty)
        #expect(try await kit.activeTunnels(in: handle, to: target.id).isEmpty)
        // memoriesForFact, at the instant the recall below runs, names it first.
        let stated = try await kit.memoriesForFact(handle, factID: fact.id, limit: 1, now: recallAt)
        #expect(stated.map(\.drawerID) == [target.id])

        let matches = try await ScopedRecall.run(
            kit: kit, handle: handle, cue: "Bruno Petrov", query: "where is the kayak kept by the lake",
            filter: .unconfirmed, wing: "", limit: 10, factMatches: 1, now: recallAt)
        let byID = Dictionary(uniqueKeysWithValues: matches.map { ($0.id, $0) })
        #expect(byID[target.id]?.source == "fact-match", "the target enters only through memoriesForFacts")
        #expect(byID[hit.id]?.source == "hit", "a cue hit keeps its first route though it is also the fact's source")
        #expect(byID[outsider.id] == nil, "the outsider is not the fact's best memory and never enters")
    }
}
