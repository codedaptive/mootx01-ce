import CognitionKit
import ContextDistillLib
import Foundation
@testable import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import Testing
@testable import AriaMCP

/// Joins the provisioned estate, real Synapse span rows, GLK/Cognition recall
/// and ARIA's public typed recall authority. Rust reads the same literal fixture.
/// Only query inference is deterministic; no model or native runtime is loaded.
@Suite("GLK and Synapse selected spans reach ARIA bestSpan", .serialized)
struct RenderedSpanTextIntegrationTests {
    private static let now = Date(timeIntervalSince1970: 1_700_000_000)
    private static let model = "rendered-span-fixture-v1"

    private struct Fixture: Decodable {
        struct Vector: Decodable {
            let name: String
            let content: String
            let subject: String
            let startWord: Int
            let endWord: Int
            let provenanceRaw: Int
            let hasSpan: Bool
            let staleVersion: Bool
            let expectedBestSpan: String?
        }
        let cases: [Vector]
    }

    private struct QueryEncoder: SpanRerankEncoding {
        let modelID = RenderedSpanTextIntegrationTests.model
        func encodeQuery(_ text: String) async throws -> [Float] {
            [1] + Array(repeating: 0, count: 383)
        }
    }

    private static func fixture() throws -> Fixture {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appendingPathComponent("../../Conformance/rendered_span_text_fixtures.json")
            .standardizedFileURL
        return try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: url))
    }

    private static func run(_ vector: Fixture.Vector) async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        guard case .new(let token) = state else {
            Issue.record("\(vector.name): fresh in-memory storage must be new")
            return
        }
        let owner = OwnerCredentials(ownerIdentifier: "rendered-span-integration")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner,
                                       identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        do {
            _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle,
                                                                  newDatabase: token, now: now)
            try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)
            let vectors = try #require(await kit.registeredVectorStore(for: handle))
            let provenance: Sensitivity
            switch vector.provenanceRaw {
            case 0: provenance = .normal
            case 16: provenance = .elevated
            case 32: provenance = .restricted
            case 48: provenance = .secret
            default: throw CocoaError(.coderInvalidValue)
            }
            // Keep adjective sensitivity normal: the real match must reach AMK,
            // where raw provenance independently withholds a restricted/secret body.
            // Row-only capture does not publish lexical candidates. The public
            // inline intake path publishes real text; nonmatching documents
            // give the query positive IDF, not fake recall candidates.
            for index in 0..<3 {
                try await kit.capture(handle, CaptureFrame(
                    content: "invoice archive receipt number \(index)", channel: .typed,
                    room: "notes", latticeAnchor: .udc("004"),
                    addedBy: "rendered-span-integration", embeddingModelID: model),
                    mode: .impatient, now: now)
            }
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: vector.content, channel: .typed, room: "notes", latticeAnchor: .udc("004"),
                addedBy: "rendered-span-integration", embeddingModelID: model,
                provenanceSensitivity: provenance, subject: vector.subject), mode: .impatient, now: now)
            if vector.hasSpan {
                let version = vector.staleVersion ? "0000000000000000"
                    : SpanContentVersion.fnv1a64(vector.content)
                let negative: [Int8] = [-127] + Array(repeating: 0, count: 383)
                let positive: [Int8] = [127] + Array(repeating: 0, count: 383)
                try await vectors.writeSpanVectors(itemID: drawer.id, modelID: model, modelVersion: "1",
                    spans: [
                        .init(index: 0, int8: negative, scale: 1.0 / 127, startWord: 0, endWord: 1,
                              contentVersion: version),
                        .init(index: 1, int8: positive, scale: 1.0 / 127,
                              startWord: vector.startWord, endWord: vector.endWord, contentVersion: version)
                    ], filedAt: now)
            }
            // Existing lifecycle seams attach a deterministic query encoder to
            // the real estate VectorStore. This does not test native model loading.
            await kit.registerSpanRerank(QueryEncoder(), spanVectors: SynapseSpanVectorReader(store: vectors),
                                         for: handle)
            let matches = try await PreciseRecall.run(kit: kit, handle: handle, query: "spanprobe",
                                                      filter: .currentlyBelieve, limit: 20, pool: 100, now: now)
            let match = try #require(matches.first(where: { $0.id == drawer.id }), "\(vector.name): real recall row")
            if vector.hasSpan {
                let hit = try #require(match.spanHit, "\(vector.name): genuine persisted span hit")
                #expect(hit.bestSpanIndex == 1, "\(vector.name): the higher-scoring stored span wins")
                #expect(hit.bestSpanStart == vector.startWord)
                #expect(hit.bestSpanEnd == vector.endWord, "the uncapped hit must reach the renderer")
            } else {
                #expect(match.spanHit == nil)
            }
            let authority = AriaV2GeniusLocusRecallLensAuthority(
                kit: kit, handle: handle, now: now,
                referenceExpansionLimits: ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64))
            let outcome = try await authority.execute(try AriaV2RecallLensRequest(
                tool: "moot_recall_precise", arguments: .object(["query": .string("spanprobe")])))
            let rows = try #require(outcome.data.objectValue?["results"]?.arrayValue)
            let row = try #require(rows.first(where: { $0.objectValue?["id"] == .string(drawer.id) })?.objectValue,
                                   "\(vector.name): captured row must survive the public projection")
            if let expected = vector.expectedBestSpan {
                let actual = try #require(row["bestSpan"]?.stringValue, "\(vector.name): bestSpan required")
                #expect(Array(actual.utf8) == Array(expected.utf8), "\(vector.name): shared byte-exact oracle")
            } else {
                #expect(row["bestSpan"] == nil, "\(vector.name): withheld/deduplicated span must be absent")
            }
        } catch {
            try await kit.close(handle)
            throw error
        }
        try await kit.close(handle)
    }

    @Test("shared literal spans cross GLK, Synapse and the public ARIA recall authority")
    func selectedSpansReachRenderedBestSpan() async throws {
        let vectors = try Self.fixture().cases
        try #require(vectors.count == 8, "both ports must exercise every shared case")
        for vector in vectors { try await Self.run(vector) }
    }
}
