import CorpusKit
@testable import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing

@Suite("Wing lexicon fold cost")
struct WingLexiconFoldCostTests {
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

    // Counts rollback-record entries per change, not a whole-state copy outside the record. The Rust
    // fold_allocations_per_change_stay_flat_as_stored_state_grows test (tests/validation/fold_allocation_cost.rs) counts allocations per change
    // and covers that shape; review covers the Swift port.
    @Test func foldRollbackRecordPerChangeStaysFlatAsStoredStateGrows() async throws {
        let shared = document("shared", revision: 1, digest: "d1", text: "anchor apple bright")
        let revised = document("shared", revision: 2, digest: "d2", text: "anchor berry calm")
        let fresh = document("fresh", revision: 1, digest: "fresh-digest", text: "fresh new words")
        let measured = [
            WingLexiconChange(sourceID: fresh.id, previous: nil, current: fresh),
            WingLexiconChange(sourceID: shared.id, previous: shared, current: revised)
        ]
        let smallExtra = document("small", revision: 1, digest: "small-digest", text: "little quiet grove")
        let bulk = (0..<210).map { i in
            document("bulk-\(i)", revision: 1, digest: "bulk-digest-\(i)",
                     text: "alpha\(i) beta\(i) gamma\(i)")
        }
        try await withMemory { smallStorage, smallStore in
            try await withMemory { largeStorage, largeStore in
                try await fold([shared, smallExtra].map {
                    WingLexiconChange(sourceID: $0.id, previous: nil, current: $0)
                }, storage: smallStorage, store: smallStore)
                try await fold(([shared] + bulk).map {
                    WingLexiconChange(sourceID: $0.id, previous: nil, current: $0)
                }, storage: largeStorage, store: largeStore)
                #expect(try await checkpoint(smallStorage).1 < 20)
                #expect(try await checkpoint(largeStorage).1 >= 500)

                let smallProbe = WingLexiconFoldProbe()
                try await WingLexiconFoldProbe.$current.withValue(smallProbe) {
                    try await fold(measured, storage: smallStorage, store: smallStore)
                }
                let largeProbe = WingLexiconFoldProbe()
                try await WingLexiconFoldProbe.$current.withValue(largeProbe) {
                    try await fold(measured, storage: largeStorage, store: largeStore)
                }
                #expect(smallProbe.pairEntries > 0)
                #expect(smallProbe.pairEntries == largeProbe.pairEntries)
            }
        }
    }
}
