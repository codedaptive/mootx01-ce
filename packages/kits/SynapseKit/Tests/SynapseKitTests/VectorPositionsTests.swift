import Testing
import Foundation
import PersistenceKit
@testable import SynapseKit

@Suite("VectorPositions")
struct VectorPositionsTests {

    @Test func vectorPositionsFindsEveryGenerationOfTheNamedItems() async throws {
        let storage = try await openInMemoryVectorStorage()
        let store = VectorStore(storage: storage)
        try await writeBinaryVector(to: store, itemID: "old", modelID: "m")
        try await store.beginShadowGeneration(modelIDs: ["m"])
        try await writeBinaryVector(to: store, itemID: "serving", modelID: "m")
        try await store.publishShadowGeneration(modelIDs: ["m"])
        try await store.beginShadowGeneration(modelIDs: ["m"])
        try await writeBinaryVector(to: store, itemID: "shadow", modelID: "m")
        try await writeBinaryVector(to: store, itemID: "serving", modelID: "m", seed: 2)
        try await writeBinaryVector(to: store, itemID: "other", modelID: "m")
        #expect(try await distinctGenerations(storage: storage, modelID: "m") == [0, 1, 2])

        let keys = try await store.vectorPositions(
            itemIDs: ["shadow", "old", "serving", "old", "absent"], in: storage.rowStore)

        #expect(keys == [
            VectorExactKey(itemID: "old", vectorIndex: 0, modelID: "m"),
            VectorExactKey(itemID: "serving", vectorIndex: 0, modelID: "m"),
            VectorExactKey(itemID: "shadow", vectorIndex: 0, modelID: "m"),
        ])
    }

    @Test func vectorPositionsOfNoItemsIsEmpty() async throws {
        let storage = try await openInMemoryVectorStorage()
        let store = VectorStore(storage: storage)
        try await writeBinaryVector(to: store, itemID: "a", modelID: "m")

        #expect(try await store.vectorPositions(itemIDs: [], in: storage.rowStore).isEmpty)
    }

    @Test func vectorPositionsReadsPastOneInListChunk() async throws {
        let storage = try await openInMemoryVectorStorage()
        let store = VectorStore(storage: storage)
        let ids = (0..<950).map { "item-\($0)" }
        try await store.addPayloads(ids.map {
            VectorPayloadInput(
                itemID: $0, vectorIndex: 0, payload: binaryPayload(seed: 1), modelID: "m",
                modelVersion: "v1", filedAt: Date(timeIntervalSince1970: 1_700_000_000))
        })

        let keys = try await store.vectorPositions(itemIDs: ids, in: storage.rowStore)

        #expect(keys.count == 950)
        #expect(keys == Set(ids.map { VectorExactKey(itemID: $0, vectorIndex: 0, modelID: "m") }))
    }

    @Test(arguments: decodeCases)
    func vectorPositionsDecodesOnlyWellFormedRows(_ row: DecodeCase) async throws {
        let storage = try await openInMemoryVectorStorage()
        let store = VectorStore(storage: storage)
        try await insertRawVectorRow(into: storage.rowStore, cells: row.cells, omitting: row.omitting)

        if let expected = row.expected {
            #expect(try await store.vectorPositions(itemIDs: ["x"], in: storage.rowStore) == expected)
        } else {
            await #expect(performing: {
                try await store.vectorPositions(itemIDs: ["x"], in: storage.rowStore)
            }, throws: isVectorDecodingFailure)
        }
    }

    @Test func vectorPositionsSeesRowsStagedInTheCallersTransaction() async throws {
        let storage = try await openInMemoryVectorStorage()
        let store = VectorStore(storage: storage)

        let keys = try await storage.transaction { txn in
            try await insertRawVectorRow(
                into: txn.rowStore, cells: ["item_id": .text("staged"), "vector_index": .int(3)])
            return try await store.vectorPositions(itemIDs: ["staged"], in: txn.rowStore)
        }

        #expect(keys == [VectorExactKey(itemID: "staged", vectorIndex: 3, modelID: "m")])
    }
}
