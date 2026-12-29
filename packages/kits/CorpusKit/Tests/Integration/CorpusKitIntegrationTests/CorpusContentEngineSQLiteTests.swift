import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SynapseKit
import Testing

@testable import CorpusKit
import CorpusKitTestSupport

@Suite("Corpus content engine on SQLite", .serialized, .scratchDirectory)
struct CorpusContentEngineSQLiteTests {
    /// The caller-supplied instant shared with the Rust content-engine fixtures.
    private let now = Date(timeIntervalSince1970: 1_700_000_000)

    /// Open a whole-content engine over a scratch SQLite canonical document store.
    private func makeStandalone() async throws
        -> (CorpusContentEngine, CorpusDocumentStore, any Storage)
    {
        let storage = try makeScratchStorage()
        let configuration = try CorpusContentConfiguration(
            mode: .standalone, indexUnit: .wholeContent)
        try await migrateStandaloneProfile(storage)
        let store = CorpusDocumentStore(storage: storage)
        let engine = try await CorpusContentEngine(
            storage: storage, configuration: configuration, source: store,
            models: [.deterministic])
        return (engine, store, storage)
    }

    private func populatedWithReleasedLane1() async throws
        -> (CorpusContentEngine, CorpusDocumentStore, any Storage)
    {
        let (engine, store, storage) = try await makeStandalone()
        try await store.put("alpha provider coverage", id: "drawer-a", now: now)
        try await store.put("beta provider coverage", id: "drawer-b", now: now)
        try await engine.indexContent(id: "drawer-a", now: now)
        try await engine.indexContent(id: "drawer-b", now: now)
        try #require(try await engine.coveredCount(modelID: "corpus-deterministic-v1") == 2)

        let claims = VectorRepresentationClaims(storage: storage)
        let lane1 = VectorRepresentationKey(
            modelID: "corpus-deterministic-v1", modelVersion: "1.0.0", vectorIndex: 1)
        try #require(try await claims.claims(consumer: "corpus").contains(lane1))
        try await claims.releaseClaim(consumer: "corpus", key: lane1)
        try #require(try await !claims.claims(consumer: "corpus").contains(lane1))
        return (engine, store, storage)
    }

    /// Read a table's text identities without depending on physical row order.
    private func itemIDs(
        _ storage: any Storage, table: String, column: String
    ) async throws -> Set<String> {
        let rows = try await storage.rowStore.query(
            table: table, where: nil, orderBy: [], limit: nil, offset: nil)
        var ids = Set<String>()
        for row in rows {
            if case let .text(value)? = row[column] {
                ids.insert(value)
            }
        }
        return ids
    }

    @Test func reindexReindexesEveryActiveContentRowOnSQLite() async throws {
        let (engine, store, storage) = try await makeStandalone()
        try await store.put("Alpha doc.", id: "a", now: now)
        try await store.put("Beta doc.", id: "b", now: now)
        #expect(try await engine.indexedContentIDs().isEmpty)
        try await engine.reindex(now: now)
        #expect(try await engine.indexedContentIDs() == ["a", "b"])
        #expect(try await itemIDs(storage, table: "vectors", column: "item_id") == ["a", "b"])

        // A forced rewrite can change surrogate row IDs, not logical vector bytes.
        // The deterministic provider has no trainable generation to shadow-swap.
        let exclusions: [String: Set<String>] = ["vectors": ["id"]]
        let before = try await DatabaseInventory.capture(
            storage: storage, tables: ["vectors"], excludingColumns: exclusions)
        try await engine.reindex(now: now)
        let after = try await DatabaseInventory.capture(
            storage: storage, tables: ["vectors"], excludingColumns: exclusions)
        #expect(before == after)
    }

    @Test func reindexReindexesEveryActiveContentRow() async throws {
        // `makeStandalone`'s steps on an InMemory estate.
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let configuration = try CorpusContentConfiguration(
            mode: .standalone, indexUnit: .wholeContent)
        try await migrateStandaloneProfile(storage)
        let store = CorpusDocumentStore(storage: storage)
        let engine = try await CorpusContentEngine(
            storage: storage, configuration: configuration, source: store,
            models: [.deterministic])
        try await store.put("Alpha doc.", id: "a", now: now)
        try await store.put("Beta doc.", id: "b", now: now)
        #expect(try await engine.indexedContentIDs().isEmpty)
        try await engine.reindex(now: now)
        #expect(try await engine.indexedContentIDs() == ["a", "b"])
        #expect(try await itemIDs(storage, table: "vectors", column: "item_id") == ["a", "b"])

        // A forced rewrite can change surrogate row IDs, not logical vector bytes.
        // The deterministic provider has no trainable generation to shadow-swap.
        let exclusions: [String: Set<String>] = ["vectors": ["id"]]
        let before = try await DatabaseInventory.capture(
            storage: storage, tables: ["vectors"], excludingColumns: exclusions)
        try await engine.reindex(now: now)
        let after = try await DatabaseInventory.capture(
            storage: storage, tables: ["vectors"], excludingColumns: exclusions)
        #expect(before == after)
    }

    /// SPEC I-21; twin: reconcile_keeps_a_released_lane1_claim_released.
    @Test func reconcileKeepsAReleasedLane1ClaimReleased() async throws {
        let (engine, _, storage) = try await populatedWithReleasedLane1()
        try await engine.reconcileConfiguredProviders(now: now)

        let claims = VectorRepresentationClaims(storage: storage)
        #expect(Set(try await claims.claims(consumer: "corpus")) == [
            VectorRepresentationKey(
                modelID: "corpus-deterministic-v1", modelVersion: "1.0.0", vectorIndex: 0)
        ])
    }

    /// SPEC I-21; twin: reconcile_claims_lane1_for_an_added_provider_only.
    @Test func reconcileClaimsLane1ForAnAddedProviderOnly() async throws {
        let (_, store, storage) = try await populatedWithReleasedLane1()
        let configuration = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
        let engine = try await CorpusContentEngine(
            storage: storage, configuration: configuration, source: store,
            models: [.deterministic, .randomIndexing(provider: RandomIndexingProvider())])
        try await engine.reconcileConfiguredProviders(now: now)
        try await engine.reindex(now: now, budget: .unbounded)
        #expect(try await engine.coveredCount(modelID: "random-indexing-v1") == 2)

        let claims = VectorRepresentationClaims(storage: storage)
        let claimed = try await claims.claims(consumer: "corpus")
        #expect(claimed.contains(VectorRepresentationKey(
            modelID: "random-indexing-v1", modelVersion: "1.1.0", vectorIndex: 0)))
        #expect(claimed.contains(VectorRepresentationKey(
            modelID: "random-indexing-v1", modelVersion: "1.1.0", vectorIndex: 1)))
        #expect(!claimed.contains(VectorRepresentationKey(
            modelID: "corpus-deterministic-v1", modelVersion: "1.0.0", vectorIndex: 1)))
    }
}
