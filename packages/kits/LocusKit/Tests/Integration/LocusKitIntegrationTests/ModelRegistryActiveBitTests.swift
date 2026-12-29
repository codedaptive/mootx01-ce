import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

@Suite(.scratchDirectory)
struct ModelRegistryActiveBitTests {
    @Test func encoderUpsertPreservesBitmap() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        _ = try await DrawerStore(storage: storage, now: TestInstant.now)
        let store = EncoderModelStore(storage: storage)
        try await store.upsert(ModelRegistryRows.encoder("a", 2))
        try await store.upsert(ModelRegistryRows.encoder("b", 3))
        let rows = try await store.all()
        #expect(rows.map(\.stateBitmap) == [2, 3])
        #expect(rows.map(\.isActive) == [false, true])
        #expect(try await store.active()?.stateBitmap == 3)
        #expect(try await store.active()?.modelID == "b")
    }

    @Test func encoderRawLegacyValuesDecode() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        _ = try await DrawerStore(storage: storage, now: TestInstant.now)
        let store = EncoderModelStore(storage: storage)
        try await store.upsert(ModelRegistryRows.encoder("a", 0))
        try await store.upsert(ModelRegistryRows.encoder("b", 0))
        try await ModelRegistryRows.setStoredBitmap(storage, table: "encoder_models", key: "model_id", id: "a", value: 0)
        try await ModelRegistryRows.setStoredBitmap(storage, table: "encoder_models", key: "model_id", id: "b", value: 1)
        let rows = try await store.all()
        #expect(rows.map(\.stateBitmap) == [0, 1])
        #expect(rows.map(\.isActive) == [false, true])
        #expect(try await store.active()?.modelID == "b")
    }

    @Test func encoderRawExtendedValuesDecode() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        _ = try await DrawerStore(storage: storage, now: TestInstant.now)
        let store = EncoderModelStore(storage: storage)
        try await store.upsert(ModelRegistryRows.encoder("a", 0))
        try await store.upsert(ModelRegistryRows.encoder("b", 0))
        try await ModelRegistryRows.setStoredBitmap(storage, table: "encoder_models", key: "model_id", id: "a", value: 2)
        #expect(try await store.active() == nil)
        try await ModelRegistryRows.setStoredBitmap(storage, table: "encoder_models", key: "model_id", id: "b", value: 3)
        let rows = try await store.all()
        #expect(rows.map(\.stateBitmap) == [2, 3])
        #expect(rows.map(\.isActive) == [false, true])
        #expect(try await store.active()?.modelID == "b")
        #expect(try await store.active()?.stateBitmap == 3)
    }

    @Test func recipeUpsertPreservesBitmap() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        _ = try await DrawerStore(storage: storage, now: TestInstant.now)
        let store = FactExtractorModelStore(storage: storage)
        try await store.upsert(ModelRegistryRows.recipe("a", 2))
        try await store.upsert(ModelRegistryRows.recipe("b", 3))
        let rows = try await store.all()
        #expect(rows.map(\.stateBitmap) == [2, 3])
        #expect(rows.map(\.isActive) == [false, true])
        #expect(try await store.active()?.stateBitmap == 3)
        #expect(try await store.active()?.recipeID == "b")
    }

    @Test func recipeRawLegacyValuesDecode() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        _ = try await DrawerStore(storage: storage, now: TestInstant.now)
        let store = FactExtractorModelStore(storage: storage)
        try await store.upsert(ModelRegistryRows.recipe("a", 0))
        try await store.upsert(ModelRegistryRows.recipe("b", 0))
        try await ModelRegistryRows.setStoredBitmap(storage, table: "fact_extractor_models", key: "recipe_id", id: "a", value: 0)
        try await ModelRegistryRows.setStoredBitmap(storage, table: "fact_extractor_models", key: "recipe_id", id: "b", value: 1)
        let rows = try await store.all()
        #expect(rows.map(\.stateBitmap) == [0, 1])
        #expect(rows.map(\.isActive) == [false, true])
        #expect(try await store.active()?.recipeID == "b")
    }

    @Test func recipeRawExtendedValuesDecode() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        _ = try await DrawerStore(storage: storage, now: TestInstant.now)
        let store = FactExtractorModelStore(storage: storage)
        try await store.upsert(ModelRegistryRows.recipe("a", 0))
        try await store.upsert(ModelRegistryRows.recipe("b", 0))
        try await ModelRegistryRows.setStoredBitmap(storage, table: "fact_extractor_models", key: "recipe_id", id: "a", value: 2)
        #expect(try await store.active() == nil)
        try await ModelRegistryRows.setStoredBitmap(storage, table: "fact_extractor_models", key: "recipe_id", id: "b", value: 3)
        let rows = try await store.all()
        #expect(rows.map(\.stateBitmap) == [2, 3])
        #expect(rows.map(\.isActive) == [false, true])
        #expect(try await store.active()?.recipeID == "b")
        #expect(try await store.active()?.stateBitmap == 3)
    }

    @Test func activeRecipeUpsertDemotesOnlyActiveBit() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        _ = try await DrawerStore(storage: storage, now: TestInstant.now)
        let store = FactExtractorModelStore(storage: storage)
        try await store.upsert(ModelRegistryRows.recipe("a", 3))
        try await store.upsert(ModelRegistryRows.recipe("b", 1))
        let rows = try await store.all()
        #expect(rows.map(\.stateBitmap) == [2, 1])
        #expect(rows.filter(\.isActive).map(\.recipeID) == ["b"])
    }

    @Test func unchangedActiveRecipeDoesNotInvalidateDebt() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let drawers = try await DrawerStore(storage: storage, now: TestInstant.now)
        let store = FactExtractorModelStore(storage: storage)
        try await store.upsert(ModelRegistryRows.recipe("a", 3))
        let id = UUID().uuidString
        try await drawers.addDrawer(Drawer(id: id, content: "content", parentNodeId: UUID().uuidString,
            addedBy: "test", filedAt: Date(timeIntervalSince1970: 1_700_000_000),
            embeddingModelID: "test", udcCode: "001"), now: TestInstant.now)
        _ = try await drawers.setFactsExtracted(drawerId: id, now: TestInstant.now)
        #expect(try await drawers.countFactExtractionDebt() == 0)
        try await store.upsert(ModelRegistryRows.recipe("a", 1))
        #expect(try await drawers.countFactExtractionDebt() == 0)
        #expect(try await drawers.getDrawer(id: id)?.areFactsExtracted == true)
        #expect(try await store.active()?.stateBitmap == 1)
    }
}
