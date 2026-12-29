import CorpusKit
import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
import CorpusKitTestSupport

@Suite("P06 wing lexicon long capture", .scratchDirectory)
struct P06WingLexiconLongCaptureTests {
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

    @Test func sqliteLongCaptureFoldsAndWorkLimitDefersWithoutRollingBackSource() async throws {
        let storage = try scratch()
        try await storage.migrate(to: CorpusProviderCountsStore.schemaDeclaration)
        try await storage.migrate(to: WingLexiconStore.payloadSchemaDeclaration)
        try await storage.migrate(to: SchemaDeclaration(kitID: "P06CanonicalFixture", version: 1,
            tables: [TableDeclaration(name: "canonical_source", columns: [.text("id", nullable: false),
                .text("content", nullable: false)], primaryKey: ["id"])], indices: [], migrations: []))
        let store = WingLexiconStore(storage: storage)
        let counts = CorpusProviderCountsStore(storage: storage)
        let model = try WingLexiconStore.modelID(wingID: wingID)
        let long = document("long", revision: 1, text: String(repeating: "orchard apricot ", count: 2300))
        let huge = document("long", revision: 2, text: String(repeating: "orchard apricot ", count: 65000))
        try await storage.transaction(isolation: .serializable) { tx in
            _ = try await tx.rowStore.insert(table: "canonical_source", values: ["id": .text(long.id), "content": .text(long.text)])
            try await store.foldMutations(wingID: wingID, changes: [WingLexiconChange(sourceID: long.id, previous: nil, current: long)], now: now, into: tx.rowStore)
        }
        let references = try await counts.references(modelID: model, modelVersion: "wing-lexicon-current-v1")
        #expect(references.count == 1 && references.first?.revision == 1)
        let initial = admittedCohort() + [long]
        #expect(try await store.rebuild(wingID: wingID, membershipRevision: "initial", cohort: initial, now: now, stillCurrent: { true }).completed)
        let before = try #require(try await counts.load(modelID: model, modelVersion: "wing-lexicon-current-v1"))
        try await storage.transaction(isolation: .serializable) { tx in
            _ = try await tx.rowStore.upsert(table: "canonical_source", values: ["id": .text(huge.id), "content": .text(huge.text)], conflictColumns: ["id"])
            try await store.foldMutations(wingID: wingID, changes: [WingLexiconChange(sourceID: huge.id, previous: long, current: huge)], now: now, into: tx.rowStore)
        }
        let canonical = try await storage.rowStore.query(table: "canonical_source", where: nil, orderBy: [], limit: 1, offset: nil)
        #expect(canonical.first?["content"] == .text(huge.text))
        let after = try #require(try await counts.load(modelID: model, modelVersion: "wing-lexicon-current-v1"))
        let beforeJSON = try #require(JSONSerialization.jsonObject(with: before.counts) as? NSDictionary)
        let afterJSON = try #require(JSONSerialization.jsonObject(with: after.counts) as? NSDictionary)
        #expect((beforeJSON["pairs"] as? NSDictionary) == (afterJSON["pairs"] as? NSDictionary))
        #expect(before.documentCount == after.documentCount)
        #expect(afterJSON["reason"] as? String == "workLimit")
        #expect(afterJSON["dirty"] as? Bool == true)
        #expect(try await counts.references(modelID: model, modelVersion: "wing-lexicon-current-v1").allSatisfy { $0.contentID != "long" })
        do { _ = try await store.neighbours(wingID: wingID, term: "apple"); Issue.record("dirty lexicon returned") }
        catch let error as WingLexiconError { #expect(error == .dirty) }
        // A wing marked workLimit stays workLimit through later folds until a
        // complete rebuild: no delta is applied to counts that are already behind.
        try await fold(store, storage, [mutation("other", previous: nil,
            current: document("other", revision: 1, text: "anchor apple fresh"))], now: now)
        let still = try #require(try await counts.load(modelID: model, modelVersion: "wing-lexicon-current-v1"))
        let stillJSON = try #require(JSONSerialization.jsonObject(with: still.counts) as? NSDictionary)
        #expect(stillJSON["reason"] as? String == "workLimit")
        #expect((stillJSON["pairs"] as? NSDictionary) == (afterJSON["pairs"] as? NSDictionary))
        do {
            _ = try await store.rebuild(wingID: wingID, membershipRevision: "oversized", cohort: admittedCohort() + [huge], now: now, stillCurrent: { true })
            Issue.record("oversized rebuild completed")
        } catch let error as WingLexiconError { #expect(error == .workLimit) }
        try await storage.transaction(isolation: .serializable) { tx in
            _ = try await tx.rowStore.delete(table: "canonical_source", where: .eq(Column(table: "canonical_source", name: "id"), .text("long")))
            try await store.foldMutations(wingID: wingID, changes: [WingLexiconChange(sourceID: huge.id, previous: huge, current: nil)], now: now, into: tx.rowStore)
        }
        #expect(try await store.rebuild(wingID: wingID, membershipRevision: "removed", cohort: admittedCohort(), now: now, stillCurrent: { true }).completed)
        let current = try #require(try await counts.load(modelID: model, modelVersion: "wing-lexicon-current-v1"))
        let currentJSON = try #require(JSONSerialization.jsonObject(with: current.counts) as? NSDictionary)
        #expect((currentJSON["pairs"] as? NSDictionary)?["orchard"] == nil)
        #expect(current.documentCount == 3)
        #expect(try await store.isCurrent(wingID: wingID, membershipRevision: "removed"))
        await storage.close()
    }
}
