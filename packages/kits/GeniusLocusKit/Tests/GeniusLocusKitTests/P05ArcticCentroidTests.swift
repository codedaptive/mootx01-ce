// P05ArcticCentroidTests.swift
// The P05 fixture, its estate environment and the suite's fold helpers; the @Test cases live in the P05ArcticCentroidTests+*.swift files.

import CorpusKit
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import QueueKit
import SubstrateTypes
@testable import SynapseKit
import Testing
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

struct P05Fixture: Decodable {
    struct Span: Decodable {
        let index: Int
        let startWord: Int
        let endWord: Int
        let int8: [Int8]
        let scale: Float
    }
    struct Source: Decodable {
        let key: String
        let id: String
        let text: String
        let sensitivity: String
        let eligible: Bool
        let spans: [Span]
    }
    struct Room: Decodable { let key: String; let sources: [Source] }
    struct Rewrite: Decodable { let sourceKey: String; let text: String }
    let query: String
    let queryVector: [Float]
    let modelVersion: String
    let rooms: [Room]
    let rewrite: Rewrite

    static func load() throws -> Self {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("Fixtures/adr032033/P05-arctic-centroids.json")
        return try JSONDecoder().decode(Self.self, from: Data(contentsOf: url))
    }
}

struct P05FixedEncoder: SpanEncoder {
    let spec = EncoderModelSpec(modelID: "arctic-test-w60", modelVersion: "1.0", dim: 2,
        queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: "p05-fixed",
        windowWords: 60, overlapDivisor: 2, maxSpans: 8, maxSequence: 512)
    func encodeQuery(_ text: String) async throws -> [Float] { [1, 0] }
    func encodeSpans(_ spans: [String]) async throws -> [[Float]] { spans.map { _ in [1, 0] } }
}

struct P05CapturedSource {
    let source: P05Fixture.Source
    let room: String
    let drawer: Drawer
}

struct P05Environment {
    let fixture: P05Fixture
    let kit: GeniusLocusKit
    let handle: EstateHandle
    let locus: LocusKit.Estate
    let vectorStore: VectorStore
    let captured: [String: P05CapturedSource]
    let now: Date
}

private func p05Sensitivity(_ value: String) -> AdjectiveSensitivity {
    switch value {
    case "elevated": .elevated
    case "restricted": .restricted
    case "secret": .secret
    default: .normal
    }
}

func p05Environment(storage: any Storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))) async throws -> P05Environment {
    let fixture = try P05Fixture.load()
    let now = Date(timeIntervalSince1970: 1_800_000_000)
    let owner = OwnerCredentials(ownerIdentifier: "p05-arctic-centroid-tests")
    let kit = GeniusLocusKit()
    let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage, owner: owner, params: EstateProvisionParams(
        estateName: "P05 Arctic and centroid fixture", kind: .glk,
        zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
        syncMode: .none, lifetime: .ephemeral), embeddingModels: [.deterministic], now: now)
    let vectorStore = try #require(await kit.vectorStores[handle])
    let locus = try await kit.estate(for: handle)
    let encoder = P05FixedEncoder()
    await kit.registerSpanEncoder(encoder, for: handle)
    await kit.registerSpanRerank(SpanEncoderQuerySeam(encoder: encoder),
        spanVectors: SynapseSpanVectorReader(store: vectorStore), head: 30, for: handle)

    var captured: [String: P05CapturedSource] = [:]
    for room in fixture.rooms {
        for source in room.sources {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: source.text, channel: .typed, room: room.key,
                latticeAnchor: .udc("000"), addedBy: "p05-tests",
                embeddingModelID: "p05-fixed", sensitivity: p05Sensitivity(source.sensitivity),
                lineageID: UUID(uuidString: source.id), wing: "engineering"), now: now.addingTimeInterval(TimeInterval(captured.count)))
            let spans = source.spans.map { span in
                SpanVectorInput(index: UInt32(span.index), int8: span.int8, scale: span.scale,
                    startWord: span.startWord, endWord: span.endWord,
                    contentVersion: SpanContentVersion.fnv1a64(source.text))
            }
            try await vectorStore.writeSpanVectors(itemID: drawer.id, modelID: encoder.spec.modelID,
                modelVersion: fixture.modelVersion, spans: spans, filedAt: now)
            captured[source.key] = P05CapturedSource(source: source, room: room.key, drawer: drawer)
        }
    }
    return P05Environment(fixture: fixture, kit: kit, handle: handle, locus: locus, vectorStore: vectorStore,
        captured: captured, now: now)
}

@Suite("P05 direct Arctic and container centroids", .serialized)
struct P05ArcticCentroidTests {
    // MARK: keyed fold

    /// Captures `count` drawers in `room` (wing "engineering") and writes one
    /// stored span vector for each, the state a span-encode batch leaves behind.
    func addEncodedDrawers(_ env: P05Environment, room: String, count: Int, tag: String) async throws -> [String] {
        var ids: [String] = []
        for i in 0..<count {
            let text = "keyed fold \(tag) drawer \(i) in \(room) with enough words to be a source"
            let drawer = try await env.kit.capture(env.handle, CaptureFrame(
                content: text, channel: .typed, room: room, latticeAnchor: .udc("000"),
                addedBy: "p05-tests", embeddingModelID: "p05-fixed", sensitivity: .normal, wing: "engineering"), now: env.now.addingTimeInterval(TimeInterval(env.captured.count + i)))
            try await env.vectorStore.writeSpanVectors(itemID: drawer.id, modelID: "arctic-test-w60",
                modelVersion: env.fixture.modelVersion,
                spans: [SpanVectorInput(index: 0, int8: [Int8(10 + i), Int8(20 + tag.count)], scale: 0.1,
                    startWord: 0, endWord: 8, contentVersion: SpanContentVersion.fnv1a64(text))],
                filedAt: env.now)
            ids.append(drawer.id)
        }
        return ids
    }

    /// Every lane checkpoint row, keyed by its checkpoint id.
    func laneCheckpoints(_ env: P05Environment) async throws -> [String: Data] {
        let checkpoints = try await env.kit.factCheckpoints(env.handle)
        var rows: [String: Data] = [:]
        for bytes in try await checkpoints.payloads(stream: .init(rawValue: "p05-container-centroids")) {
            guard let object = (try? JSONSerialization.jsonObject(with: bytes)) as? [String: Any],
                  object["accumulator"] != nil, let nodeID = object["nodeId"] as? String,
                  let space = (object["accumulator"] as? [String: Any])?["spaceId"] as? String else { continue }
            rows["lane:" + CorpusContentDigest.digest(Data((nodeID + "|" + space).utf8))] = bytes
        }
        return rows
    }

    /// Every member row, keyed by its id `"<sourceID>|<lane key>"`.
    func memberRows(_ env: P05Environment) async throws -> [String: Data] {
        let checkpoints = try await env.kit.factCheckpoints(env.handle)
        let rows = try await checkpoints.payloads(stream: .init(rawValue: "p05-container-members"), idPrefix: "")
        return Dictionary(uniqueKeysWithValues: rows.map { ($0.id.rawValue, $0.payload) })
    }

    /// Lane key -> the member sources of its live incarnation, restricted to `sources`.
    func membership(_ env: P05Environment, of sources: [String]) async throws -> [String: Set<String>] {
        let lanes = try await laneCheckpoints(env).mapValues { json($0)["incarnation"] as? Int }
        var result: [String: Set<String>] = [:]
        for (id, bytes) in try await memberRows(env) {
            let parts = id.split(separator: "|", maxSplits: 1).map(String.init)
            guard parts.count == 2, sources.contains(parts[0]),
                  let live = lanes[parts[1]] ?? nil, json(bytes)["incarnation"] as? Int == live else { continue }
            result[parts[1], default: []].insert(parts[0])
        }
        return result
    }

    /// Rewind both checkpoint streams to an earlier snapshot.
    func rewind(_ env: P05Environment, lanes: [String: Data], members: [String: Data]) async throws {
        let checkpoints = try await env.kit.factCheckpoints(env.handle)
        let laneStream = StreamID(rawValue: "p05-container-centroids"), memberStream = StreamID(rawValue: "p05-container-members")
        var writes: [QueueCheckpointWrite] = []
        for (key, _) in try await laneCheckpoints(env) where lanes[key] == nil {
            writes.append(.init(id: JobID(rawValue: key), stream: laneStream, payload: nil))
        }
        for (key, bytes) in lanes { writes.append(.init(id: JobID(rawValue: key), stream: laneStream, payload: bytes)) }
        for (id, _) in try await memberRows(env) where members[id] == nil {
            writes.append(.init(id: JobID(rawValue: id), stream: memberStream, payload: nil))
        }
        for (id, bytes) in members { writes.append(.init(id: JobID(rawValue: id), stream: memberStream, payload: bytes)) }
        #expect(try await checkpoints.commit(writes, stamp: HLC(physicalTime: 1, logicalCount: 0, nodeID: 0)))
    }

    func json(_ data: Data) -> NSDictionary {
        ((try? JSONSerialization.jsonObject(with: data)) as? NSDictionary) ?? [:]
    }
}
