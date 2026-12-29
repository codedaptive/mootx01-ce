import Testing
import Foundation
import PersistenceKit
@testable import SynapseKit

@Suite("VectorKeys")
struct VectorKeysTests {

    struct Case: Sendable, CustomTestStringConvertible {
        let modelID: String
        let vectorIndex: Int
        let modelVersion: String
        let expected: Set<VectorExactKey>
        var testDescription: String { "\(modelID)/\(vectorIndex)/\(modelVersion)" }
    }

    static let cases: [Case] = [
        Case(modelID: "m", vectorIndex: 0, modelVersion: "v1", expected: [
            VectorExactKey(itemID: "a", vectorIndex: 0, modelID: "m"),
            VectorExactKey(itemID: "b", vectorIndex: 0, modelID: "m"),
            VectorExactKey(itemID: "c", vectorIndex: 0, modelID: "m"),
        ]),
        Case(modelID: "m", vectorIndex: 0, modelVersion: "v2", expected: [
            VectorExactKey(itemID: "d", vectorIndex: 0, modelID: "m"),
        ]),
        Case(modelID: "m", vectorIndex: 1, modelVersion: "v1", expected: [
            VectorExactKey(itemID: "e", vectorIndex: 1, modelID: "m"),
        ]),
        Case(modelID: "other", vectorIndex: 0, modelVersion: "v1", expected: [
            VectorExactKey(itemID: "f", vectorIndex: 0, modelID: "other"),
        ]),
        Case(modelID: "m", vectorIndex: 0, modelVersion: "v9", expected: []),
    ]

    func input(_ item: String, _ index: UInt32, _ model: String, _ version: String) -> VectorPayloadInput {
        VectorPayloadInput(
            itemID: item, vectorIndex: index,
            payload: index == 0 ? binaryPayload(seed: 1) : VectorPayload(floats: [1, 0, 0, 0]),
            modelID: model, modelVersion: version, filedAt: Date(timeIntervalSince1970: 1_700_000_000))
    }

    @Test(arguments: cases)
    func vectorKeysFindsEveryGenerationOfOneModelPositionAndVersion(_ row: Case) async throws {
        let storage = try await openInMemoryVectorStorage()
        let store = VectorStore(storage: storage)
        try await store.addPayloads([
            input("a", 0, "m", "v1"), input("d", 0, "m", "v2"),
            input("e", 1, "m", "v1"), input("f", 0, "other", "v1"),
        ])
        try await store.beginShadowGeneration(modelIDs: ["m"])
        try await store.addPayloads([input("b", 0, "m", "v1")])
        try await store.publishShadowGeneration(modelIDs: ["m"])
        try await store.beginShadowGeneration(modelIDs: ["m"])
        try await store.addPayloads([input("c", 0, "m", "v1")])
        #expect(try await distinctGenerations(storage: storage, modelID: "m") == [0, 1, 2])

        let keys = try await store.vectorKeys(
            modelID: row.modelID, vectorIndex: row.vectorIndex, modelVersion: row.modelVersion,
            in: storage.rowStore)

        #expect(keys == row.expected)
    }

    @Test func vectorKeysRejectsANegativeVectorIndex() async throws {
        let storage = try await openInMemoryVectorStorage()
        let store = VectorStore(storage: storage)

        await #expect(throws: SynapseKitError.invalidPayload("vectorIndex must be non-negative, got -1")) {
            try await store.vectorKeys(modelID: "m", vectorIndex: -1, modelVersion: "v1", in: storage.rowStore)
        }
    }

    @Test(arguments: refusedCases)
    func vectorKeysRefusesARowWithAValidItemIDItCannotDecode(_ row: RefusedCase) async throws {
        let storage = try await openInMemoryVectorStorage()
        let store = VectorStore(storage: storage)
        try await insertRawVectorRow(into: storage.rowStore, cells: row.cells, omitting: row.omitting)

        await #expect(performing: {
            try await store.vectorKeys(
                modelID: row.modelID, vectorIndex: row.vectorIndex, modelVersion: row.modelVersion,
                in: storage.rowStore)
        }, throws: isVectorDecodingFailure)
    }

    @Test(arguments: skippedCases)
    func vectorKeysSkipsARowWhoseItemIDIsMissingOrNotText(_ row: RefusedCase) async throws {
        let storage = try await openInMemoryVectorStorage()
        let store = VectorStore(storage: storage)
        try await insertRawVectorRow(into: storage.rowStore, cells: row.cells, omitting: row.omitting)
        try await insertRawVectorRow(into: storage.rowStore, cells: ["item_id": .text("ok")])

        let keys = try await store.vectorKeys(
            modelID: row.modelID, vectorIndex: row.vectorIndex, modelVersion: row.modelVersion,
            in: storage.rowStore)

        #expect(keys == [VectorExactKey(itemID: "ok", vectorIndex: 0, modelID: "m")])
    }
}
