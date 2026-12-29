// StoreBlockHandleTests+Fixtures.swift: store, input, row and seed helpers of the suite.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

extension StoreBlockHandleTests {
    func makeStore(hnswThreshold: UInt32? = nil) async throws -> (VectorStore, any Storage) {
        let base = try makeScratchStorage()
        try await base.open(schema: VectorStore.schemaDeclaration)
        let wrapped = BlockHandleOnlyStorage(wrapping: base)
        let store = hnswThreshold.map { VectorStore(storage: wrapped, hnswThreshold: $0) }
            ?? VectorStore(storage: wrapped)
        return (store, base)
    }

    func input(_ item: String, _ model: String = "model-a", _ floats: [Float] = [0.1, 0.2, 0.3]) -> VectorPayloadInput {
        VectorPayloadInput(itemID: item, vectorIndex: 0, payload: VectorPayload(floats: floats),
                           modelID: model, modelVersion: "1.0.0", filedAt: now)
    }

    func vectorRows(_ base: any Storage) async throws -> Int {
        try await base.rowStore.count(table: "vectors", where: nil)
    }

    /// The `generation` of each `vectors` row for `itemID`, read through `rows`.
    func generations(_ itemID: String, in rows: any RowStore) async throws -> [Int64] {
        try await rows.query(table: "vectors",
            where: .eq(Column(table: "vectors", name: "item_id"), .text(itemID)),
            orderBy: [], limit: nil, offset: nil)
            .compactMap { if case .int(let g)? = $0["generation"] { return g } else { return nil } }
    }

    /// Serving rows for model-s and model-b at generation 0, then a building
    /// shadow (generation 1) for model-b. Returns the wrapped storage and the
    /// base storage the assertions read.
    func seedServingAndShadow() async throws -> (wrapped: any Storage, base: any Storage) {
        let base = try makeScratchStorage()
        try await base.open(schema: VectorStore.schemaDeclaration)
        let wrapped = BlockHandleOnlyStorage(wrapping: base)
        let seeder = VectorStore(storage: wrapped)
        try await seeder.addPayloads([input("s0", "model-s"), input("b0", "model-b")])
        let shadow = try await seeder.beginShadowGeneration(modelIDs: ["model-b"])
        #expect(shadow["model-b"] == 1, "Seed: model-b's first shadow must be generation 1")
        return (wrapped, base)
    }
}
