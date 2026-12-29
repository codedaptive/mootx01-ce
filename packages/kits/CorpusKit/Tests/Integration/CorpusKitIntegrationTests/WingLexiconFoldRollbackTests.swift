import CorpusKit
import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing

@Suite("Wing lexicon fold rollback")
struct WingLexiconFoldRollbackTests {
    private let wingID = "2f17c1ab-86b5-48a1-9d46-80e077660701"
    private let now = Date(timeIntervalSince1970: 1)

    private struct Checkpoint: Codable {
        let generation: String?
        let membershipRevision: String
        let dirty: Bool
        let reason: String?
        var pairs: [String: [String: UInt64]]
    }

    private func withMemory(_ body: (any Storage, WingLexiconStore) async throws -> Void) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.migrate(to: CorpusProviderCountsStore.schemaDeclaration)
        try await storage.migrate(to: WingLexiconStore.payloadSchemaDeclaration)
        try await body(storage, WingLexiconStore(storage: storage))
    }

    private func document(_ id: String, revision: Int64, digest: String, text: String) -> WingLexiconDocument {
        WingLexiconDocument(id: id, revision: revision, digest: digest, text: text,
                            rawState: 0, rawSensitivity: 0)
    }

    private func fold(_ changes: [WingLexiconChange], storage: any Storage, store: WingLexiconStore) async throws {
        let wingID = wingID, now = now
        try await storage.transaction(isolation: .serializable) { tx in
            try await store.foldMutations(wingID: wingID, changes: changes, now: now, into: tx.rowStore)
        }
    }

    private func checkpoint(_ storage: any Storage) async throws -> (Checkpoint, Int) {
        let row = try #require(try await CorpusProviderCountsStore(storage: storage).load(
            modelID: WingLexiconStore.modelID(wingID: wingID), modelVersion: "wing-lexicon-current-v1"))
        return (try JSONDecoder().decode(Checkpoint.self, from: row.counts), row.vocabSize)
    }

    @Test func aFailedChangeRestoresItsStartingPairsExactly() async throws {
        let initial = document("source-a", revision: 1, digest: "d1", text: "anchor apple bright")
        let mismatchedText = document("source-a", revision: 1, digest: "d1", text: "anchor apple bright missing")
        let revised = document("source-a", revision: 2, digest: "d2", text: "anchor berry calm")
        let oversized = document("source-a", revision: 2, digest: "d2",
                                 text: String(repeating: "orchard apricot ", count: 65000))
        for (previous, current, reason) in [(mismatchedText, revised, "revisedSource"),
                                             (initial, oversized, "workLimit")] {
            try await withMemory { storage, store in
                try await fold([WingLexiconChange(sourceID: initial.id, previous: nil, current: initial)],
                               storage: storage, store: store)
                let before = try await checkpoint(storage).0
                #expect(!before.pairs.isEmpty)
                try await fold([WingLexiconChange(sourceID: initial.id, previous: previous, current: current)],
                               storage: storage, store: store)
                let after = try await checkpoint(storage).0
                #expect(after.pairs == before.pairs, "rollback for \(reason)")
                #expect(after.reason == reason)
            }
        }

        try await withMemory { storage, store in
            let sourceB = document("source-b", revision: 1, digest: "b1", text: "anchor apple")
            let sourceA = document("source-a", revision: 1, digest: "a1", text: "quiet orchard")
            try await fold([sourceB, sourceA].map {
                WingLexiconChange(sourceID: $0.id, previous: nil, current: $0)
            }, storage: storage, store: store)
            let countsStore = CorpusProviderCountsStore(storage: storage)
            let row = try #require(try await countsStore.load(
                modelID: WingLexiconStore.modelID(wingID: wingID), modelVersion: "wing-lexicon-current-v1"))
            var seeded = try JSONDecoder().decode(Checkpoint.self, from: row.counts)
            #expect(seeded.pairs["anchor"]?["apple"] == 1)
            seeded.pairs["anchor"]?["apple"] = UInt64.max
            let replacement = PersistedCounts(modelID: row.modelID, modelVersion: row.modelVersion,
                counts: try JSONEncoder().encode(seeded), documentCount: row.documentCount,
                vocabSize: row.vocabSize, updatedAt: row.updatedAt)
            try await storage.transaction(isolation: .serializable) { tx in
                try await countsStore.upsert(replacement, into: tx.rowStore)
            }
            let before = try await checkpoint(storage).0
            #expect(before.pairs["anchor"]?["apple"] == UInt64.max)
            // The subtract writes first, so restoration always undoes earlier writes when the add overflows.
            let revisedA = document("source-a", revision: 2, digest: "a2", text: "anchor apple")
            try await fold([WingLexiconChange(sourceID: sourceA.id, previous: sourceA, current: revisedA)],
                           storage: storage, store: store)
            let after = try await checkpoint(storage).0
            #expect(after.pairs == before.pairs, "rollback after merge overflow")
            #expect(after.reason == "workLimit")
        }
    }
}
