import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

@Suite(.scratchDirectory)
struct RegistryActiveBitTests {
    private func value(_ storage: SQLiteStorage, table: String, key: String, id: String) async throws -> TypedValue? {
        try await storage.rowStore.query(table: table,
            where: .eq(Column(table: table, name: key), .text(id)),
            orderBy: [], limit: 1, offset: nil).first?["is_active"]
    }

    @Test func encoderActivationPreservesOtherBits() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        _ = try await DrawerStore(storage: storage, now: TestInstant.now)
        let registry = EncoderModelStore(storage: storage)
        try await registry.upsert(ModelRegistryRows.encoder("a"))
        try await registry.upsert(ModelRegistryRows.encoder("b"))
        try await ModelRegistryRows.setStoredBitmap(storage, table: "encoder_models", key: "model_id", id: "a", value: 3)
        try await ModelRegistryRows.setStoredBitmap(storage, table: "encoder_models", key: "model_id", id: "b", value: 2)
        _ = try await registry.activate(modelID: "b")
        #expect(try await value(storage, table: "encoder_models", key: "model_id", id: "a") == .int(2))
        #expect(try await value(storage, table: "encoder_models", key: "model_id", id: "b") == .int(3))
    }

    @Test func recipeActivationPreservesOtherBits() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        _ = try await DrawerStore(storage: storage, now: TestInstant.now)
        let registry = FactExtractorModelStore(storage: storage)
        try await registry.upsert(ModelRegistryRows.recipe("a"))
        try await registry.upsert(ModelRegistryRows.recipe("b"))
        try await ModelRegistryRows.setStoredBitmap(storage, table: "fact_extractor_models", key: "recipe_id", id: "a", value: 3)
        try await ModelRegistryRows.setStoredBitmap(storage, table: "fact_extractor_models", key: "recipe_id", id: "b", value: 2)
        _ = try await registry.activate(recipeID: "b")
        #expect(try await value(storage, table: "fact_extractor_models", key: "recipe_id", id: "a") == .int(2))
        #expect(try await value(storage, table: "fact_extractor_models", key: "recipe_id", id: "b") == .int(3))
    }

    enum FactExtractionReader: Sendable {
        case publishExtractedFacts, markFactExtractionRejected, markFactExtractionSettled
    }

    struct FactExtractionCase: Sendable {
        let reader: FactExtractionReader
        let storedBitmap: Int64
        let result: Int?
        let settled: Bool
    }

    @Test(arguments: [
        FactExtractionCase(reader: .publishExtractedFacts, storedBitmap: 3, result: 1, settled: true),
        FactExtractionCase(reader: .publishExtractedFacts, storedBitmap: 2, result: nil, settled: false),
        FactExtractionCase(reader: .markFactExtractionRejected, storedBitmap: 3, result: 1, settled: true),
        FactExtractionCase(reader: .markFactExtractionRejected, storedBitmap: 2, result: nil, settled: false),
        FactExtractionCase(reader: .markFactExtractionSettled, storedBitmap: 3, result: 1, settled: true),
        FactExtractionCase(reader: .markFactExtractionSettled, storedBitmap: 2, result: nil, settled: false),
    ])
    func factExtractionReadersAcceptRecipeWithOtherBits(_ row: FactExtractionCase) async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        let registry = FactExtractorModelStore(storage: storage)
        try await registry.upsert(ModelRegistryRows.recipe("a"))
        try await ModelRegistryRows.setStoredBitmap(storage, table: "fact_extractor_models", key: "recipe_id",
                                                    id: "a", value: row.storedBitmap)
        let id = UUID().uuidString
        let filedAt = Date(timeIntervalSince1970: 1_700_000_000)
        try await store.addDrawer(Drawer(id: id, content: "test content", parentNodeId: UUID().uuidString,
                                         addedBy: "test", filedAt: filedAt, embeddingModelID: "test", udcCode: "001"), now: filedAt)
        let result: Int?
        switch row.reader {
        case .publishExtractedFacts:
            let fact = KGFact(id: UUID().uuidString, subject: "test", predicate: "is", object: "content",
                              sourceDrawerID: id, evidenceQuote: "test content",
                              extractionSchemaVersion: "v1", filedAt: filedAt)
            result = try await store.publishExtractedFacts(sourceID: id, expectedContent: "test content",
                                                           recipeID: "a", facts: [fact], now: filedAt)
        case .markFactExtractionRejected:
            result = try await store.markFactExtractionRejected(sourceID: id, expectedContent: "test content",
                                                                recipeID: "a", now: filedAt)
        case .markFactExtractionSettled:
            result = try await store.markFactExtractionSettled(sourceID: id, expectedContent: "test content",
                                                               recipeID: "a", now: filedAt)
        }
        #expect(result == row.result)
        #expect(try await store.getDrawer(id: id)?.areFactsExtracted == row.settled)
    }
}
