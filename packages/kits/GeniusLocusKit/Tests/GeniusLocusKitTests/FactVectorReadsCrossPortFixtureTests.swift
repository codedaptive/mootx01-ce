// FactVectorReadsCrossPortFixtureTests.swift
//
// Cross-port golden pins for the five fact reads (FactVectorReads.swift).
// One shared fixture per read under Tests/Conformance/:
//
//   fact_vector_nearest_fixture.json            factsNearest (.vector probe)
//   fact_vector_lexical_fixture.json            factsMatchingText
//   fact_vector_memories_for_fact_fixture.json  memoriesForFact
//   fact_vector_facts_for_memory_fixture.json   factsForMemory
//   fact_vector_facts_like_fact_fixture.json    factsLikeFact
//
// `memoriesForFacts` (the batch form) is pinned against `memoriesForFact` on
// the memories_for_fact fixture's estate: every fixture fact, a repeated id
// and an unknown id, at several limits, must read exactly as the single read.
//
// Each fixture carries the facts, the drawers, their int8 rows and scales,
// the probe and the expected ordered ids with scores and halves. The rows
// are written straight through `VectorStore.writeSpanVectors` under the
// fixture's model id, made the estate's active `encoder_models` row; no
// encoder is registered, so nothing is encoded. Drawer ids are minted at
// capture, so fixtures name drawers by key. The Rust port loads the same
// files unchanged. Scores compare exactly (Float32 for the vector reads,
// Double for the BM25 read).

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
import SynapseKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite("Fact vector reads cross-port fixtures", .serialized)
struct FactVectorReadsCrossPortFixtureTests {

    struct Row: Decodable {
        let index: UInt32
        let int8: [Int8]
        let scale: Float
    }
    struct FactSpec: Decodable {
        let id: String
        let subject: String
        let predicate: String
        let object: String
        let search_projection: String
        let source_drawer: String
        let retired: Bool
        let rows: [Row]
    }
    struct DrawerSpec: Decodable {
        let key: String
        let content: String
        let sensitivity: String
        let span_indexed: Bool
        let rows: [Row]
    }
    struct Probe: Decodable {
        let kind: String
        let vector: [Float]?
        let text: String?
        let fact_id: String?
        let drawer: String?
    }
    struct Expected: Decodable {
        let id: String
        let score: Double?
        let half: String?
        let span_index: UInt32?
        let source_drawer: String
    }
    struct Fixture: Decodable {
        let description: String
        var read: String
        let model_id: String
        let model_version: String
        let dim: Int
        let facts: [FactSpec]
        let drawers: [DrawerSpec]
        let probe: Probe
        let limit: Int
        let expected: [Expected]
    }

    /// One observed result row, normalised across the three match types so
    /// the comparison is one loop. `id` is a fact id, or a drawer KEY.
    struct Observed: Equatable, CustomStringConvertible {
        let id: String
        let score: Double
        let half: String?
        let spanIndex: UInt32?
        let sourceDrawer: String
        var description: String {
            "\(id) score=\(score) half=\(half ?? "-") span=\(spanIndex.map(String.init) ?? "-") src=\(sourceDrawer)"
        }
    }

    private static let now = Date(timeIntervalSince1970: 1_790_000_000)

    private func load(_ name: String) throws -> Fixture {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Conformance")
            .appendingPathComponent(name)
        return try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: url))
    }

    private func inputs(_ rows: [Row], contentVersion: String) -> [SpanVectorInput] {
        rows.map { SpanVectorInput(index: $0.index, int8: $0.int8, scale: $0.scale,
                                   startWord: 0, endWord: 1, contentVersion: contentVersion) }
    }

    private func sensitivity(_ raw: String) throws -> AdjectiveSensitivity {
        switch raw {
        case "normal": return .normal
        case "elevated": return .elevated
        case "restricted": return .restricted
        case "secret": return .secret
        default: throw FixtureError.unknown("sensitivity \(raw)")
        }
    }

    enum FixtureError: Error { case unknown(String) }

    /// Build the fixture estate and run its read.
    private func run(_ fixture: Fixture) async throws -> [Observed] {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-fact-vector-fixture")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let params = EstateProvisionParams(
            estateName: "Fact Vector Fixture Estate", kind: .glk,
            zoomWindowLow: 1, zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: owner, params: params, embeddingModels: [.deterministic], now: Self.now)
        defer { Task { try? await kit.close(handle) } }
        let vectorStore = try #require(await kit.vectorStores[handle])
        let estate = try await kit.estate(for: handle)

        // The fixture model is the estate's one active encoder model. Activated
        // before anything is written, so its bit clears touch nothing.
        let registry = EncoderModelStore(storage: storage)
        try await registry.upsert(EncoderModelRow(
            modelID: fixture.model_id, modelVersion: fixture.model_version, dim: fixture.dim,
            queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: "fixture",
            windowWords: 60, overlapDivisor: 2, maxSpans: 8, maxSequence: 256))
        try await registry.activate(modelID: fixture.model_id)
        #expect(await kit.registeredSpanEncoder(for: handle) == nil)

        var drawerIDByKey: [String: String] = [:]
        for spec in fixture.drawers {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: spec.content, channel: .typed, room: "fact-vector-fixture",
                latticeAnchor: .udc("000"), addedBy: "fact-vector-fixture",
                embeddingModelID: "test-model-v1", sensitivity: try sensitivity(spec.sensitivity)), now: Self.now.addingTimeInterval(TimeInterval(drawerIDByKey.count)))
            drawerIDByKey[spec.key] = drawer.id
            if spec.span_indexed { _ = try await estate.setSpanIndexed(drawerId: drawer.id, now: Self.now) }
            if !spec.rows.isEmpty {
                try await vectorStore.writeSpanVectors(
                    itemID: drawer.id, modelID: fixture.model_id, modelVersion: fixture.model_version,
                    spans: inputs(spec.rows, contentVersion: "fixture"), filedAt: Self.now)
            }
        }
        let keyByDrawerID = Dictionary(uniqueKeysWithValues: drawerIDByKey.map { ($1, $0) })
        func key(_ drawerID: String) -> String { drawerID.isEmpty ? "" : (keyByDrawerID[drawerID] ?? "?\(drawerID)") }

        for spec in fixture.facts {
            let source = spec.source_drawer.isEmpty ? "" : try #require(drawerIDByKey[spec.source_drawer])
            let extraction = KGFactExtractionMetadata(
                evidenceQuote: "", evidenceStart: -1, evidenceEnd: -1,
                evidenceStartUTF8Byte: -1, evidenceEndUTF8Byte: -1, sourceDigest: "",
                extractorProviderID: "", extractorModelID: "", extractorModelVersion: "",
                extractionSchemaVersion: "", searchProjection: spec.search_projection,
                searchProjectionVersion: spec.search_projection.isEmpty ? "" : "fixture",
                operationalBitmap: 0)
            _ = try await kit.captureKGFact(
                handle, id: spec.id, subject: spec.subject, predicate: spec.predicate,
                object: spec.object, sourceDrawerID: source, extraction: extraction, now: Self.now)
            if spec.retired {
                try await kit.retireKGFact(handle, rowID: spec.id, changedBy: "fixture", now: Self.now)
            }
            // Rows after any retirement, so a retired fact still HAS rows and
            // the read proves it ignores them.
            if !spec.rows.isEmpty {
                try await vectorStore.writeSpanVectors(
                    itemID: spec.id, modelID: fixture.model_id, modelVersion: fixture.model_version,
                    spans: inputs(spec.rows, contentVersion: source), filedAt: Self.now)
            }
        }

        let probe = fixture.probe
        switch fixture.read {
        case "facts_nearest":
            let vector = try #require(probe.vector)
            return try await kit.factsNearest(handle, probe: .vector(vector), limit: fixture.limit).map {
                Observed(id: $0.factID, score: Double($0.score), half: $0.half.rawValue,
                         spanIndex: nil, sourceDrawer: key($0.sourceDrawerID))
            }
        case "facts_matching_text":
            return try await kit.factsMatchingText(handle, text: try #require(probe.text), limit: fixture.limit).map {
                Observed(id: $0.factID, score: $0.score, half: nil, spanIndex: nil, sourceDrawer: key($0.sourceDrawerID))
            }
        case "memories_for_fact":
            return try await kit.memoriesForFact(handle, factID: try #require(probe.fact_id), limit: fixture.limit, now: Self.now).map {
                Observed(id: key($0.drawerID), score: Double($0.score), half: $0.half.rawValue,
                         spanIndex: $0.spanIndex, sourceDrawer: "")
            }
        case "facts_for_memory":
            let drawerKey = try #require(probe.drawer)
            let drawerID = try #require(drawerIDByKey[drawerKey])
            return try await kit.factsForMemory(handle, drawerID: drawerID, limit: fixture.limit, now: Self.now).map {
                Observed(id: $0.factID, score: Double($0.score), half: $0.half.rawValue,
                         spanIndex: nil, sourceDrawer: key($0.sourceDrawerID))
            }
        case "facts_like_fact":
            return try await kit.factsLikeFact(handle, factID: try #require(probe.fact_id), limit: fixture.limit).map {
                Observed(id: $0.factID, score: Double($0.score), half: $0.half.rawValue,
                         spanIndex: nil, sourceDrawer: key($0.sourceDrawerID))
            }
        case "memories_for_facts_parity":
            // Every fixture fact (retired and row-less ones included), one id
            // repeated and one unknown, so absence and dedup are covered too.
            let ids = fixture.facts.map(\.id) + [fixture.facts[0].id, "fact-not-in-fixture"]
            for limit in [fixture.limit, 1, 100] {
                let batch = try await kit.memoriesForFacts(handle, factIDs: ids, limit: limit, now: Self.now)
                for id in Set(ids) {
                    let single = try await kit.memoriesForFact(handle, factID: id, limit: limit, now: Self.now)
                    #expect((batch[id] ?? []) == single, "fact \(id) limit \(limit)")
                    #expect((batch[id] == nil) == single.isEmpty, "fact \(id) limit \(limit): absent iff empty")
                }
                #expect(Set(batch.keys).isSubset(of: Set(ids)))
            }
            return try await kit.memoriesForFacts(handle, factIDs: ids, limit: fixture.limit, now: Self.now)[
                try #require(probe.fact_id)]?.map {
                Observed(id: key($0.drawerID), score: Double($0.score), half: $0.half.rawValue,
                         spanIndex: $0.spanIndex, sourceDrawer: "")
            } ?? []
        default:
            throw FixtureError.unknown("read \(fixture.read)")
        }
    }

    private func check(_ name: String, read: String? = nil) async throws {
        var fixture = try load(name)
        if let read { fixture.read = read }
        let observed = try await run(fixture)
        let isFloatRead = fixture.read != "facts_matching_text"
        let expected = fixture.expected.map { e in
            Observed(id: e.id,
                     score: e.score.map { isFloatRead ? Double(Float($0)) : $0 } ?? .nan,
                     half: e.half, spanIndex: e.span_index, sourceDrawer: e.source_drawer)
        }
        #expect(observed == expected,
                "\(name): observed [\(observed.map(\.description).joined(separator: "; "))] expected [\(expected.map(\.description).joined(separator: "; "))]")
    }

    @Test("factsNearest matches fact_vector_nearest_fixture.json")
    func nearest() async throws { try await check("fact_vector_nearest_fixture.json") }

    @Test("factsMatchingText matches fact_vector_lexical_fixture.json")
    func lexical() async throws { try await check("fact_vector_lexical_fixture.json") }

    @Test("memoriesForFact matches fact_vector_memories_for_fact_fixture.json")
    func memoriesForFact() async throws { try await check("fact_vector_memories_for_fact_fixture.json") }

    @Test("memoriesForFacts reads each fact exactly as memoriesForFact on fact_vector_memories_for_fact_fixture.json")
    func memoriesForFactsParity() async throws {
        try await check("fact_vector_memories_for_fact_fixture.json", read: "memories_for_facts_parity")
    }

    @Test("factsForMemory matches fact_vector_facts_for_memory_fixture.json")
    func factsForMemory() async throws { try await check("fact_vector_facts_for_memory_fixture.json") }

    @Test("factsLikeFact matches fact_vector_facts_like_fact_fixture.json")
    func factsLikeFact() async throws { try await check("fact_vector_facts_like_fact_fixture.json") }
}
