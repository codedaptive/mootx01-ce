import Testing
import Foundation
import PersistenceKit
@testable import SynapseKit

@Suite("HasServingVectors")
struct HasServingVectorsTests {

    struct Case: Sendable, CustomTestStringConvertible {
        let name: String
        let rows: [[String: TypedValue]]
        let expected: Bool
        var testDescription: String { name }
    }

    static let cases: [Case] = [
        Case(name: "no rows", rows: [], expected: false),
        Case(name: "a serving row", rows: [[:]], expected: true),
        Case(name: "another model's row", rows: [["model_id": .text("other")]], expected: false),
        Case(name: "vector_index 4294967296", rows: [["vector_index": .int(4_294_967_296)]], expected: false),
        Case(name: "negative vector_index", rows: [["vector_index": .int(-1)]], expected: false),
        Case(
            name: "int8 payload longer than dim",
            rows: [["kind": .int(2), "dim": .int(4), "scale": .float(1)]], expected: false),
        Case(name: "unknown kind", rows: [["kind": .int(99)]], expected: false),
        Case(
            name: "undecodable rows and a good one",
            rows: [["vector_index": .int(-1)], ["vector_index": .int(1), "kind": .int(99)], [:]], expected: true),
    ]

    @Test(arguments: cases)
    func hasServingVectorsCountsOnlyDecodableRowsOfTheModel(_ row: Case) async throws {
        let storage = try await openInMemoryVectorStorage()
        let store = VectorStore(storage: storage)
        for cells in row.rows { try await insertRawVectorRow(into: storage.rowStore, cells: cells) }

        #expect(try await store.hasServingVectors(modelID: "m") == row.expected)
    }

    @Test func hasServingVectorsIgnoresSupersededRows() async throws {
        let store = VectorStore(storage: try await openInMemoryVectorStorage())
        try await writeBinaryVector(to: store, itemID: "a", modelID: "m")
        try await store.beginShadowGeneration(modelIDs: ["m"])
        #expect(try await store.hasServingVectors(modelID: "m"))

        try await store.publishShadowGeneration(modelIDs: ["m"])

        #expect(try await store.hasServingVectors(modelID: "m") == false)
    }

    @Test func hasServingVectorsIgnoresABuildingShadowUntilItIsPublished() async throws {
        let store = VectorStore(storage: try await openInMemoryVectorStorage())
        try await store.beginShadowGeneration(modelIDs: ["m"])
        try await writeBinaryVector(to: store, itemID: "a", modelID: "m")
        #expect(try await store.hasServingVectors(modelID: "m") == false)

        try await store.publishShadowGeneration(modelIDs: ["m"])

        #expect(try await store.hasServingVectors(modelID: "m"))
    }

    @Test func hasServingVectorsReadsPastAFullPageOfUndecodableRows() async throws {
        let storage = try await openInMemoryVectorStorage()
        let store = VectorStore(storage: storage)
        for row in 0..<256 {
            let id = try #require(UUID(uuidString: String(format: "00000000-0000-0000-0000-%012d", row)))
            try await insertRawVectorRow(
                into: storage.rowStore,
                cells: ["id": .uuid(id), "item_id": .text("bad-\(row)"), "vector_index": .int(-1)])
        }
        #expect(try await store.hasServingVectors(modelID: "m") == false)

        let last = try #require(UUID(uuidString: "FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF"))
        try await insertRawVectorRow(into: storage.rowStore, cells: ["id": .uuid(last)])

        #expect(try await store.hasServingVectors(modelID: "m"))
    }
}
