import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit

func openInMemoryVectorStorage() async throws -> any Storage {
    let storage = inMemory()
    try await storage.open(schema: VectorStore.schemaDeclaration)
    return storage
}

func insertRawVectorRow(
    into rows: any RowStore, cells: [String: TypedValue] = [:], omitting: Set<String> = []
) async throws {
    let validRow: [String: TypedValue] = [
        "id": .uuid(UUID()), "item_id": .text("x"), "vector_index": .int(0), "model_id": .text("m"),
        "model_version": .text("v1"), "kind": .int(0), "dim": .int(256),
        "payload": .blob(Data(repeating: 0xAB, count: 32)), "scale": .null,
        "filed_at": .timestamp(Date(timeIntervalSince1970: 1_700_000_000)), "generation": .int(0),
    ]
    let values = validRow.merging(cells) { _, cell in cell }.filter { !omitting.contains($0.key) }
    _ = try await rows.insert(table: "vectors", values: values)
}

func isVectorDecodingFailure(_ error: any Error) -> Bool {
    if case SynapseKitError.decodingFailure = error { return true }
    return false
}

extension VectorPositionsTests {
    struct DecodeCase: Sendable, CustomTestStringConvertible {
        let name: String
        let cells: [String: TypedValue]
        var omitting: Set<String> = []
        let expected: Set<VectorExactKey>?
        var testDescription: String { name }
    }

    static let decodeCases: [DecodeCase] = [
        DecodeCase(
            name: "vector_index 4294967295", cells: ["vector_index": .int(4_294_967_295)],
            expected: [VectorExactKey(itemID: "x", vectorIndex: 4_294_967_295, modelID: "m")]),
        DecodeCase(name: "vector_index 4294967296", cells: ["vector_index": .int(4_294_967_296)], expected: nil),
        DecodeCase(name: "negative vector_index", cells: ["vector_index": .int(-1)], expected: nil),
        DecodeCase(name: "vector_index as text", cells: ["vector_index": .text("0")], expected: nil),
        DecodeCase(name: "model_id as int", cells: ["vector_index": .int(0), "model_id": .int(9)], expected: nil),
        DecodeCase(
            name: "model_id missing", cells: ["vector_index": .int(0)], omitting: ["model_id"], expected: nil),
    ]
}

extension VectorKeysTests {
    struct RefusedCase: Sendable, CustomTestStringConvertible {
        let name: String
        var cells: [String: TypedValue] = [:]
        var omitting: Set<String> = []
        let modelID: String
        let vectorIndex: Int
        let modelVersion: String
        var testDescription: String { name }
    }

    static let refusedCases: [RefusedCase] = [
        RefusedCase(
            name: "vector_index 4294967296", cells: ["vector_index": .int(4_294_967_296)],
            modelID: "m", vectorIndex: 4_294_967_296, modelVersion: "v1"),
        RefusedCase(
            name: "vector_index as float", cells: ["vector_index": .float(0)],
            modelID: "m", vectorIndex: 0, modelVersion: "v1"),
    ]

    static let skippedCases: [RefusedCase] = [
        RefusedCase(
            name: "item_id as int", cells: ["item_id": .int(7)], modelID: "m", vectorIndex: 0, modelVersion: "v1"),
        RefusedCase(
            name: "item_id missing", omitting: ["item_id"], modelID: "m", vectorIndex: 0, modelVersion: "v1"),
    ]
}
