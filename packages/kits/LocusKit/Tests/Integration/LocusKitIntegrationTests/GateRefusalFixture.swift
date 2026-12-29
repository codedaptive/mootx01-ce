// The published source and fact the gate-refusal tests refuse to change.
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

enum GateRefusalFixture {
    static let now = Date(timeIntervalSince1970: 1_790_000_000)
    static let content = "Jack's birthday is June 20th."
    static let sourceID = "11111111-1111-4111-8111-111111111111"
    static let schema = "kgfact-extraction-v1"

    static func fact(_ id: String, version: String) -> KGFact {
        KGFact(id: id, subject: "Jack", predicate: "birthday", object: "June 20th",
               sourceDrawerID: sourceID, evidenceQuote: "Jack's birthday is June 20th",
               extractorModelVersion: version, extractionSchemaVersion: schema, filedAt: now)
    }

    static func fixture() async throws -> (DrawerStore, SQLiteStorage) {
        let storage = try TestStorage.sqliteThrowing(TestStorage.tempURL())
        let store = try await DrawerStore(storage: storage, now: now)
        let recipes = FactExtractorModelStore(storage: storage)
        for version in ["r1", "r2"] {
            try await recipes.upsert(FactExtractorModelRow(
                recipeID: version, providerID: "test-provider", modelID: "test-model",
                modelVersion: version, schemaVersion: schema, extractorKind: "closure",
                maximumInputCharacters: 16_384, maximumFactsPerSource: 16))
        }
        _ = try await recipes.activate(recipeID: "r1")
        try await store.addDrawer(Drawer(id: sourceID, content: content,
            parentNodeId: "00000000-0000-4000-8000-000000000001", addedBy: "test", filedAt: now,
            embeddingModelID: "test-v1", udcCode: "001"), now: now)
        let filed = try await store.publishExtractedFacts(
            sourceID: sourceID, expectedContent: content, recipeID: "r1",
            facts: [fact("fact-old", version: "r1")], now: now)
        #expect(filed == 1)
        let stored = try #require(try await store.getKGFact(id: "fact-old"))
        let adjective = (stored.adjectiveBitmap & ~((63 << 6) | (63 << 12))) | (48 << 6) | (32 << 12)
        _ = try await storage.rowStore.update(
            table: "kg_facts", values: ["adjectiveBitmap": .bitmap(adjective)],
            where: .eq(Column(table: "kg_facts", name: "id"), .text("fact-old")))
        _ = try await recipes.activate(recipeID: "r2")
        return (store, storage)
    }
}
