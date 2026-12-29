import Foundation
import Testing
import EngramLib
import PersistenceKit
@testable import SynapseKit

@Suite(.scratchDirectory)
struct VectorsForItemServingGenerationTests {
    @Test func vectors_for_item_serving_generation_after_reindex() async throws {
        let model = "item-read-model"
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage)

        for (index, block) in [(UInt32(0), UInt64(0xAA)), (1, 0xAB)] {
            try await store.addPayload(itemID: "k", vectorIndex: index,
                                       payload: VectorPayload(engram: Engram(blocks: block, 0, 0, 0)),
                                       modelID: model, modelVersion: "v1",
                                       filedAt: Date(timeIntervalSince1970: 1_700_000_000))
        }
        _ = try await store.beginShadowGeneration(modelIDs: [model])
        for (index, block) in [(UInt32(0), UInt64(0xBB)), (1, 0xBC)] {
            try await store.addPayload(itemID: "k", vectorIndex: index,
                                       payload: VectorPayload(engram: Engram(blocks: block, 0, 0, 0)),
                                       modelID: model, modelVersion: "v2",
                                       filedAt: Date(timeIntervalSince1970: 1_700_000_001))
        }
        try await store.publishShadowGeneration(modelIDs: [model])

        let rows = try await storage.rowStore.query(table: "vectors", where: .and([
            .eq(Column(table: "vectors", name: "item_id"), .text("k")),
            .eq(Column(table: "vectors", name: "model_id"), .text(model))
        ]), orderBy: [], limit: nil, offset: nil)
        #expect(rows.filter { $0["generation"] == .int(0) }.count == 2)
        #expect(rows.filter { $0["generation"] == .int(1) }.count == 2)

        let vectors = try await store.vectors(forItemID: "k").sorted { $0.vectorIndex < $1.vectorIndex }
        #expect(vectors.count == 2)
        #expect(vectors.map(\.vectorIndex) == [0, 1])
        #expect(vectors.map(\.engram) == [Engram(blocks: 0xBB, 0, 0, 0), Engram(blocks: 0xBC, 0, 0, 0)])
        await storage.close()
    }
}
