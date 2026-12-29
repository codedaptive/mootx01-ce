import Foundation
import Testing
import EngramLib
import PersistenceKit
@testable import SynapseKit

@Suite(.scratchDirectory)
struct GetPayloadServingGenerationTests {
    @Test func getPayloadServesTheServingGenerationAfterReindex() async throws {
        let model = "point-read-model"
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage)

        try await store.addVector(itemID: "k", engram: Engram(blocks: 0xAA, 0, 0, 0),
                                  modelID: model, modelVersion: "v1",
                                  filedAt: Date(timeIntervalSince1970: 1_700_000_000))
        _ = try await store.beginShadowGeneration(modelIDs: [model])
        try await store.addVector(itemID: "k", engram: Engram(blocks: 0xBB, 0, 0, 0),
                                  modelID: model, modelVersion: "v2",
                                  filedAt: Date(timeIntervalSince1970: 1_700_000_001))
        try await store.publishShadowGeneration(modelIDs: [model])

        let rows = try await storage.rowStore.query(table: "vectors", where: .and([
            .eq(Column(table: "vectors", name: "item_id"), .text("k")),
            .eq(Column(table: "vectors", name: "vector_index"), .int(0)),
            .eq(Column(table: "vectors", name: "model_id"), .text(model))
        ]), orderBy: [], limit: nil, offset: nil)
        #expect(rows.count == 2)
        #expect(rows.filter { $0["generation"] == .int(0) }.count == 1)
        #expect(rows.filter { $0["generation"] == .int(1) }.count == 1)
        let registry = try await storage.rowStore.query(
            table: "vector_generations",
            where: .eq(Column(table: "vector_generations", name: "model_id"), .text(model)),
            orderBy: [], limit: nil, offset: nil)
        #expect(registry.count == 1)
        #expect(registry.first?["serving_generation"] == .int(1))

        let payload = try #require(await store.getPayload(itemID: "k", vectorIndex: 0, modelID: model))
        let vector = try await store.getVector(itemID: "k", modelID: model)
        #expect(try payload.asEngram() == Engram(blocks: 0xBB, 0, 0, 0))
        #expect(vector == Engram(blocks: 0xBB, 0, 0, 0))
        await storage.close()
    }
}
