// The read-under-grant suites' shared estate and transcript models. The audit decorator it installs is
// GrantAuditStorage.swift and GrantAuditLog.swift.
import CorpusKit
import EngramLib
import Foundation
@testable import SynapseKit
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import AriaMCP

struct ReadUnderGrantFixture {
    let kit: GeniusLocusKit
    let handle: EstateHandle
    let storage: InMemoryStorage
    let dispatcher: ToolDispatcher
    let ids: [String]

    static func open(transcript: Bool = false) async throws -> Self {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "read-grant-\(UUID())")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000))
        var ids: [String] = []
        for label in ["A", "B", "C"] {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: transcript
                    ? "User: read signal git status alpha beta \(label)\nAssistant: retained evidence epsilon zeta eta theta"
                    : "```bash\nread_signal && git status --short\n``` \(label)",
                channel: .typed, room: "grant", latticeAnchor: .udc("362.4"), addedBy: "test",
                embeddingModelID: "test-model-v1", sensitivity: .normal, subject: "grant \(label)"),
                mode: .impatient, now: Date())
            ids.append(drawer.id)
        }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        return Self(kit: kit, handle: handle, storage: storage, dispatcher: dispatcher, ids: ids)
    }

    func prepareTranscript() async throws {
        let corpusStorage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        let corpus = try await CorpusContentEngine(storage: corpusStorage,
            configuration: CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent),
            source: LocusDrawerCorpusContentSource(estate: try await kit.estate(for: handle)),
            models: [.lsa(provider: GrantFloatProvider())])
        for id in ids { try await corpus.indexContent(id: id, now: Date()) }
        try await kit.registerCorpus(corpus, for: handle)
        let vectorStorage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        try await vectorStorage.open(schema: VectorStore.schemaDeclaration)
        let vectors = VectorStore(storage: vectorStorage)
        let record = GeniusLocusKit.defaultEncoderModelRow(isActive: true)
        let encoder = GrantSpanEncoder(spec: EncoderModelSpec(row: record))
        try await kit.seedDefaultEncoderModelIfAbsent(for: handle)
        await kit.registerSpanEncoder(encoder, for: handle)
        await kit.registerSpanRerank(SpanEncoderQuerySeam(encoder: encoder),
            spanVectors: SynapseSpanVectorReader(store: vectors), for: handle)
        await kit.registerPairScorer(GrantPairScorer(), for: handle)
        for id in ids {
            let drawer = try #require(try await kit.drawerById(in: handle, rowID: id))
            try await vectors.writeSpanVectors(itemID: id, modelID: record.modelID,
                modelVersion: record.modelVersion, spans: (0..<3).map { index in
                    SpanVectorInput(index: UInt32(index), int8: Array(repeating: 1, count: 384), scale: 0.01,
                        startWord: index, endWord: index + 1,
                        contentVersion: SpanContentVersion.fnv1a64(drawer.content))
                }, filedAt: Date())
        }
    }

    func grant(failing: String?) async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        for id in ids.prefix(2) {
            try await kit.mutate(handle, MutateFrame(rowID: id, kind: .correctSensitivity(.restricted)), now: now)
        }
        await kit.installGrantAuditStorage(handle, storage: GrantAuditStorage(base: storage,
            failedID: failing.flatMap(UUID.init(uuidString:))))
        await dispatcher.sensitivityUnlockLedger.grantSecret(now: Date())
    }

    func readRows() async throws -> [UUID] {
        try await storage.auditLog.iterate(after: nil, rowID: nil, limit: 10000)
            .filter { $0.verb == "sensitivityReadUnderGrant" }.map(\.rowId)
    }

    func link(_ from: String, _ to: String, proposed: Bool = false) async throws -> String {
        // This TunnelCaptureFrame leaves lifecycle at .active, so a proposed tunnel is filed through moot_link_memories.
        if proposed {
            let reply = try await dispatcher.dispatch(name: "moot_link_memories", arguments: .object([
                "from_id": .string(from), "to_id": .string(to), "relationship": .string("references"), "proposed": .bool(true),
            ]))
            return try #require(reply.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["tunnel_id"]?.stringValue, "\(reply)")
        }
        return try await kit.captureTunnel(handle, TunnelCaptureFrame(
            sourceWing: "study", sourceRoom: "grant", targetWing: "study", targetRoom: "grant",
            label: "relates", addedBy: "test", sourceDrawerId: from, targetDrawerId: to,
            kind: .references), now: Date()).id
    }
}

private struct GrantFloatProvider: EmbeddingProvider, @unchecked Sendable {
    let modelID = "test-miniLM-v1"
    let modelVersion = "1.0.0"
    func embed(_ text: String) async throws -> Engram { .zero }
    func embedFloat(_ text: String) async throws -> [Float] {
        text.isEmpty ? [] : Array(repeating: 0.05, count: 384)
    }
}

private struct GrantSpanEncoder: SpanEncoder {
    let spec: EncoderModelSpec
    func encodeQuery(_ text: String) async throws -> [Float] {
        Array(repeating: Float(1) / Float(384).squareRoot(), count: 384)
    }
    func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
        spans.map { _ in Array(repeating: Float(1) / Float(384).squareRoot(), count: 384) }
    }
}

private struct GrantPairScorer: PairScorer {
    let profile: CrossEncoderProfile = .minilmL6
    var backend: String { "test" }
    func score(query: String, spans: [String]) async throws -> [Float] {
        Array(repeating: 1, count: spans.count)
    }
}
