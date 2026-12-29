import CorpusKit
import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
import CorpusKitTestSupport

@Suite("P06 wing lexicon source revisions on SQLite", .scratchDirectory)
struct P06WingLexiconStoreSQLiteTests {
    private let now = Date(timeIntervalSince1970: 1_790_000_000)
    private let wingID = "2f17c1ab-86b5-48a1-9d46-80e077660701"

    private func scratch() throws -> any Storage {
        let url = TestScratch.directory
            .appendingPathComponent("p06-lexicon-\(UUID().uuidString).sqlite3")
        return try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)))
    }

    private func document(_ id: String, revision: Int64, text: String) -> WingLexiconDocument {
        WingLexiconDocument(id: id, revision: revision,
            digest: String(repeating: String((id.utf8.first ?? 97) % 16, radix: 16), count: 64),
            text: text, rawState: 0, rawSensitivity: 0)
    }

    private func admittedCohort(rewritten: Bool = false) -> [WingLexiconDocument] {
        [document("source-a", revision: rewritten ? 2 : 1,
                  text: rewritten ? "anchor berry bright" : "anchor apple bright"),
         document("source-b", revision: 1, text: "anchor apple calm"),
         document("source-c", revision: 1, text: "anchor apple clear")]
    }

    private func mutation(_ id: String, previous: WingLexiconDocument?, current: WingLexiconDocument?) -> WingLexiconChange {
        WingLexiconChange(sourceID: id, previous: previous, current: current)
    }

    /// Fold `changes` in ONE call inside one transaction of `storage`.
    private func fold(_ store: WingLexiconStore, _ storage: any Storage,
                      _ changes: [WingLexiconChange], now: Date) async throws {
        let wingID = wingID
        try await storage.transaction(isolation: .serializable) { tx in
            try await store.foldMutations(wingID: wingID, changes: changes, now: now, into: tx.rowStore)
        }
    }

    private func lexiconStorage() async throws -> (any Storage, WingLexiconStore) {
        let storage = try scratch()
        try await storage.migrate(to: CorpusProviderCountsStore.schemaDeclaration)
        try await storage.migrate(to: WingLexiconStore.payloadSchemaDeclaration)
        return (storage, WingLexiconStore(storage: storage))
    }

    private func countsRow(_ storage: any Storage) async throws -> PersistedCounts {
        try #require(try await CorpusProviderCountsStore(storage: storage).load(
            modelID: WingLexiconStore.modelID(wingID: wingID), modelVersion: "wing-lexicon-current-v1"))
    }

    private func pairs(_ row: PersistedCounts) throws -> NSDictionary? {
        (try JSONSerialization.jsonObject(with: row.counts) as? NSDictionary)?["pairs"] as? NSDictionary
    }

    @Test func sameSourceRevisionFoldsOnceAndRewriteOrDeletionInvalidatesRead() async throws {
        let (storage, store) = try await lexiconStorage()
        let initial = admittedCohort()
        try await fold(store, storage, initial.map { mutation($0.id, previous: nil, current: $0) }, now: now)
        let first = try await countsRow(storage)
        #expect(first.documentCount == initial.count)
        try await fold(store, storage, initial.map { mutation($0.id, previous: nil, current: $0) },
                       now: now.addingTimeInterval(1))
        #expect(try await countsRow(storage).documentCount == first.documentCount,
            "replaying the same source revisions must not increment the admitted source count")

        // A rewrite without the old document cannot be subtracted: the wing is
        // marked for a rebuild instead of serving counts it cannot vouch for.
        let rewritten = admittedCohort(rewritten: true)
        try await fold(store, storage, [mutation(rewritten[0].id, previous: nil, current: rewritten[0])],
                       now: now.addingTimeInterval(2))
        let state = try #require(JSONSerialization.jsonObject(with: try await countsRow(storage).counts) as? NSDictionary)
        #expect(state["reason"] as? String == "revisedSource")
        do {
            _ = try await store.neighbours(wingID: wingID, term: "anchor")
            Issue.record("a rewritten source must invalidate the published lexicon")
        } catch let error as WingLexiconError {
            #expect(error == .dirty)
        }
        #expect(try await store.owedWings().contains(wingID))

        let rebuilt = try await store.rebuild(wingID: wingID, membershipRevision: "membership-2",
            cohort: rewritten, now: now.addingTimeInterval(3), stillCurrent: { true })
        #expect(rebuilt.completed)
        let neighbors = try await store.neighbours(wingID: wingID, term: "anchor")
        #expect(neighbors.generation == rebuilt.newGeneration)
        #expect(neighbors.neighbours.contains(where: { $0.termID == "apple" }))

        try await store.markDirty(wingID: wingID, reason: "deletedSource", now: now.addingTimeInterval(4))
        do {
            _ = try await store.neighbours(wingID: wingID, term: "anchor")
            Issue.record("deletion must make the contaminated lexicon unavailable")
        } catch let error as WingLexiconError {
            #expect(error == .dirty)
        }
        #expect(try await store.owedWings().contains(wingID))
        await storage.close()
    }
    @Test func mutationFoldsAndDuplicateReplayDoesNotDoubleCounts() async throws {
        let (storage, store) = try await lexiconStorage()
        let initial = admittedCohort()
        for row in initial {
            try await storage.transaction(isolation: .serializable) { tx in
                try await store.foldMutations(wingID: wingID, changes: [
                    WingLexiconChange(sourceID: row.id, previous: nil, current: row)], now: now, into: tx.rowStore)
            }
        }
        let revised = admittedCohort(rewritten: true)
        for _ in 0..<2 {
            try await storage.transaction(isolation: .serializable) { tx in
                try await store.foldMutations(wingID: wingID, changes: [
                    WingLexiconChange(sourceID: initial[0].id, previous: initial[0], current: revised[0])],
                    now: now, into: tx.rowStore)
            }
        }
        #expect(try await countsRow(storage).documentCount == 3)
        let report = try await store.rebuild(wingID: wingID, membershipRevision: "revised",
            cohort: revised, now: now, stillCurrent: { true })
        #expect(report.completed)
        let read = try await store.neighbours(wingID: wingID, term: "berry")
        #expect(!read.neighbours.isEmpty)
        await storage.close()
    }

    /// A run of inserts, a rewrite with its old evidence, a rewrite without it
    /// and a deletion: folded in one call they store exactly what folding them
    /// one call (and one transaction) at a time stores, references too.
    @Test func batchFoldStoresWhatOneAtATimeFoldsStore() async throws {
        let documents = (0..<40).map { i in
            document(String(format: "source-%02d", i), revision: 1,
                     text: "anchor term\(i % 7) term\(i % 11) shared words \(i)")
        }
        let rewrite = document("source-03", revision: 2, text: "anchor rewritten body text")
        let blind = document("source-05", revision: 2, text: "anchor blind rewrite")
        var mutations = documents.map { mutation($0.id, previous: nil, current: $0) }
        mutations.append(mutation("source-03", previous: documents[3], current: rewrite))
        mutations.append(mutation("source-07", previous: documents[7], current: nil))
        mutations.append(mutation("source-05", previous: nil, current: blind))
        mutations.append(mutation("source-09", previous: documents[9], current: nil))
        let (batched, batchStore) = try await lexiconStorage()
        try await fold(batchStore, batched, mutations, now: now)
        let (single, singleStore) = try await lexiconStorage()
        for one in mutations { try await fold(singleStore, single, [one], now: now) }
        let a = try await countsRow(batched), b = try await countsRow(single)
        #expect(try pairs(a) == pairs(b))
        #expect(a.documentCount == b.documentCount && a.vocabSize == b.vocabSize)
        let model = try WingLexiconStore.modelID(wingID: wingID)
        func refs(_ storage: any Storage) async throws -> [String] {
            try await CorpusProviderCountsStore(storage: storage).references(modelID: model,
                modelVersion: "wing-lexicon-current-v1").map { "\($0.contentID):\($0.revision):\($0.digest)" }.sorted()
        }
        #expect(try await refs(batched) == refs(single))
        await batched.close(); await single.close()
    }
}
