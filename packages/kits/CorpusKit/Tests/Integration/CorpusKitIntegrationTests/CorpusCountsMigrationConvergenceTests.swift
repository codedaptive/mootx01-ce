import CorpusKit
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import Testing

@Suite("CorpusCountsMigrationConvergence", .serialized, .scratchDirectory)
struct CorpusCountsMigrationConvergenceTests {
    @Test("fresh v4 and migrated v4 stores hold the same terms after a reopen", arguments: ["fresh", "migrated"])
    func freshAndMigratedV4Converge(_ origin: String) async throws {
        let current = CorpusProviderCountsStore.schemaDeclaration
        let storage = try makeScratchStorage()
        if origin == "migrated" {
            try await seedCounts(storage, version: 3)
            try await migrateSchema(of: storage, to: current, admission: mintSchemaUpgradeAdmission())
            try await CorpusProviderCountsStore.invalidateAllCounts(in: storage.rowStore)
        } else {
            try await storage.migrate(to: current)
        }
        try await CorpusProviderCountsStore(storage: storage).replaceTermPayloads(
            modelID: "random-indexing-v1",
            terms: [
                (term: "delta", vector: Data(repeating: 10, count: 8)),
                (term: "epsilon", vector: Data(repeating: 11, count: 8)),
                (term: "zeta", vector: Data(repeating: 12, count: 8))
            ],
            into: storage.rowStore)
        await storage.close()

        let reopened = try SQLiteStorage(configuration: storage.configuration)
        try await reopened.openExisting(schema: current)
        let loaded = try await CorpusProviderCountsStore(storage: reopened)
            .loadTermPayloads(modelID: "random-indexing-v1")
            .sorted { $0.term < $1.term }
        #expect(loaded.map { $0.term } == ["delta", "epsilon", "zeta"])
        #expect(loaded.map { $0.vector } == [
            Data(repeating: 10, count: 8), Data(repeating: 11, count: 8), Data(repeating: 12, count: 8)
        ])
        await reopened.close()
    }

    /// deleteAll must clear EVERY layout — v3 vocab AND the v4 pair. The v4
    /// A failure to clear the v4 pair left dictionary/payload rows behind, and the
    /// restore path PREFERS the v4 pair, so the stale vocabulary shadowed the truth.
    @Test("deleteAll clears v3 vocab and the v4 dictionary/payload pair")
    func deleteAllClearsEveryLayout() async throws {
        let storage = try makeScratchStorage()
        try await storage.migrate(to: CorpusProviderCountsStore.schemaDeclaration)
        let store = CorpusProviderCountsStore(storage: storage)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        try await store.upsert(PersistedCounts(
            modelID: "random-indexing-v1", modelVersion: "1",
            counts: Data("blob".utf8), documentCount: 1, vocabSize: 1, updatedAt: now))
        try await store.replaceVocab(
            modelID: "random-indexing-v1", modelVersion: "1",
            terms: [(term: "legacy", vector: Data([9]))], into: storage.rowStore)
        try await store.replaceTermPayloads(
            modelID: "random-indexing-v1",
            terms: [(term: "modern", vector: Data([7]))], into: storage.rowStore)
        // Populated pre-state in BOTH layouts (falsification anchor).
        #expect(try await store.loadTermPayloads(modelID: "random-indexing-v1").count == 1)
        #expect(try await store.loadVocab(modelID: "random-indexing-v1", modelVersion: "1").count == 1)

        try await store.deleteAll()

        #expect(try await store.loadTermPayloads(modelID: "random-indexing-v1").isEmpty,
                "v4 payloads must not survive deleteAll — stale v4 shadows the restore path")
        #expect(try await store.loadVocab(modelID: "random-indexing-v1", modelVersion: "1").isEmpty,
                "v3 vocab must not survive deleteAll")
        let dictRows = try await storage.rowStore.query(
            table: "corpus_provider_term_dictionary", where: .isTrue,
            orderBy: [], limit: nil, offset: nil)
        #expect(dictRows.isEmpty, "dictionary rows must not survive deleteAll")
        await storage.close()
    }
}
