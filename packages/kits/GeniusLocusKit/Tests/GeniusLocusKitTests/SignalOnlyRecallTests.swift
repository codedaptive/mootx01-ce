// P01 contract tests. Synthetic vectors prove dispatch and scope, not RI quality.
// Rust reads the same JSON fixture; expectations are hand-authored contract cases.
import Foundation
import Testing
import CorpusKit
import CorpusKitProviders
import EngramLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

struct P01Fixture: Decodable, Sendable {
    struct Source: Decodable, Sendable {
        let key: String
        let text: String
        let wing: String
        let vector: [Float]
    }
    struct Expected: Decodable, Sendable {
        let authorized_wing: String
        let dense_first: String
        let lexical_first: String
        let outside_lexical_head: String
        let excluded_provider_calls: Int
        let selected_float_calls: Int
        let candidate_origin: String
        let representation: String
        let fallback: String
    }
    let query: String
    let model: String
    let model_alias: String
    let excluded_model: String
    let query_vector: [Float]
    let sources: [Source]
    let expected: Expected
    let invalid_modes: [String]
    let valid_scope_json: [String]
    let invalid_scope_json: [String]

    static func load() throws -> Self {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Fixtures/adr032033/P01-signal-only.json")
        return try JSONDecoder().decode(Self.self, from: Data(contentsOf: url))
    }
}

final class P01Calls: @unchecked Sendable {
    private let lock = NSLock()
    private var counts: [String: Int] = [:]
    func record(_ key: String) { lock.lock(); defer { lock.unlock() }; counts[key, default: 0] += 1 }
    func reset() { lock.lock(); defer { lock.unlock() }; counts = [:] }
    func count(_ key: String) -> Int { lock.lock(); defer { lock.unlock() }; return counts[key, default: 0] }
}

private struct P01Provider: EmbeddingProvider {
    let modelID: String
    let modelVersion = "1.0.0"
    let fixture: P01Fixture
    let calls: P01Calls
    func embed(_ text: String) async throws -> Engram {
        calls.record("\(modelID).binary")
        return .zero
    }
    func embedFloat(_ text: String) async throws -> [Float] {
        calls.record("\(modelID).float")
        if text == fixture.query { return fixture.query_vector }
        return fixture.sources.first { $0.text == text }?.vector ?? [0, 0, 0, 1]
    }
}

private struct P01Graph: GraphCache {
    let calls: P01Calls
    func graphScore(for drawerID: String) -> Float { calls.record("graph"); return 0.5 }
}

private struct P01SpanEncoder: SpanRerankEncoding {
    let modelID = "p01-arctic-spy"
    let calls: P01Calls
    func encodeQuery(_ text: String) async throws -> [Float] {
        calls.record("arctic"); return [1, 0, 0, 0]
    }
}

private struct P01SpanRows: SpanVectorReading {
    let calls: P01Calls
    func spanVectors(itemIDs: [String], modelID: String) async throws -> [String: [SpanRerankVector]] {
        calls.record("span-rows"); return [:]
    }
}

struct P01PairScorer: PairScorer {
    let profile: CrossEncoderProfile = .minilmL6
    let calls: P01Calls
    var backend: String { "p01-spy" }
    func score(query: String, spans: [String]) async throws -> [Float] {
        calls.record("minilm-score")
        return Array(repeating: 0.5, count: spans.count)
    }
}

@Suite("P01 independent stored-signal recall", .serialized)
struct SignalOnlyRecallTests {

    struct Seed {
        let kit: GeniusLocusKit
        let handle: EstateHandle
        let corpus: CorpusContentEngine
        let fixture: P01Fixture
        let ids: [String: String]
        let calls: P01Calls
    }

    func seed(registerCorpus: Bool = true, registerScorer: Bool = true) async throws -> Seed {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let fixture = try P01Fixture.load()
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "p01-contract-owner")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner, now: now)
        let calls = P01Calls()
        let corpus = try await attachedCorpus(
            kit, handle,
            models: [
                .randomIndexing(provider: P01Provider(modelID: fixture.model, fixture: fixture, calls: calls)),
                .lsa(provider: P01Provider(modelID: fixture.excluded_model, fixture: fixture, calls: calls))
            ])
        var ids: [String: String] = [:]
        for source in fixture.sources {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: source.text, channel: .typed, room: "p01-signals",
                latticeAnchor: .udc("000"), addedBy: "p01-tests",
                embeddingModelID: "p01-test", wing: source.wing), now: now.addingTimeInterval(TimeInterval(ids.count)))
            ids[source.key] = drawer.id
            try await corpus.indexContent(id: drawer.id, now: Date(timeIntervalSince1970: 1_700_000_000))
        }
        if registerCorpus {
            try await kit.registerCorpus(corpus, for: handle)
            let vectors = await corpus.sharedVectorStore
            await kit.registerVectorStore(vectors, for: handle)
        }
        await kit.registerGraphCache(P01Graph(calls: calls), for: handle)
        await kit.registerSpanRerank(P01SpanEncoder(calls: calls), spanVectors: P01SpanRows(calls: calls), for: handle)
        if registerScorer { await kit.registerPairScorer(P01PairScorer(calls: calls), for: handle) }
        calls.reset()
        return Seed(kit: kit, handle: handle, corpus: corpus, fixture: fixture, ids: ids, calls: calls)
    }

    func request(_ seed: Seed, model: String? = nil, mode: String = "only", wing: String? = nil, budget: Int? = nil) -> SignalReadRequest {
        SignalReadRequest(
            query: seed.fixture.query,
            signal: SignalSelector(kind: .dense, model: model ?? seed.fixture.model_alias, scope: .estate),
            mode: mode,
            filter: .all([.unconfirmed, .inWing(wing ?? seed.fixture.expected.authorized_wing)]),
            limit: 1, budget: budget)
    }

    /// Positive control: the same scorer must be reached by an explicit ordinary
    /// rerank. This prevents a disconnected spy from giving a vacuous zero.
    func ordinaryRerank(_ seed: Seed) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .full,
                               limit: 10, ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: .matrixAware, limit: 10,
            fallback: .failClosed, queryText: seed.fixture.query, origin: .internal,
            rerankDirective: .apply())
    }
}
