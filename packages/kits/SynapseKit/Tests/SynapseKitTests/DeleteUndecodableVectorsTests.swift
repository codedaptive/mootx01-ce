import Testing
import Foundation
import PersistenceKit
@testable import SynapseKit

@Suite("DeleteUndecodableVectors")
struct DeleteUndecodableVectorsTests {

    struct Case: Sendable, CustomTestStringConvertible {
        let name: String
        var cells: [String: TypedValue] = [:]
        var omitting: Set<String> = []
        var testDescription: String { name }
    }

    static let cases: [Case] = [
        Case(name: "vector_index 4294967296", cells: ["vector_index": .int(4_294_967_296)]),
        Case(name: "negative vector_index", cells: ["vector_index": .int(-1)]),
        Case(name: "vector_index as text", cells: ["vector_index": .text("0")]),
        Case(name: "vector_index as float", cells: ["vector_index": .float(0)]),
        Case(name: "model_id as int", cells: ["model_id": .int(9)]),
        Case(name: "model_id missing", omitting: ["model_id"]),
    ]

    @Test(arguments: cases)
    func onlyUndecodableRowsOfTheNamedItemsGoAtEveryGeneration(_ bad: Case) async throws {
        let storage = try await openInMemoryVectorStorage()
        let store = VectorStore(storage: storage)
        for (item, generation) in [("x", Int64(0)), ("x", 3), ("y", 0)] {
            try await insertRawVectorRow(
                into: storage.rowStore,
                cells: bad.cells.merging([
                    "item_id": .text(item), "generation": .int(generation), "model_version": .text("bad-\(item)"),
                ]) { $1 },
                omitting: bad.omitting)
        }
        let decodable: [[String: TypedValue]] = [
            ["model_version": .text("x-first")],
            ["model_version": .text("x-last"), "vector_index": .int(4_294_967_295)],
            ["model_version": .text("x-shadow"), "generation": .int(3)],
            ["model_version": .text("x-bad-payload"), "vector_index": .int(5), "kind": .int(99)],
            ["model_version": .text("y-first"), "item_id": .text("y")],
        ]
        for cells in decodable { try await insertRawVectorRow(into: storage.rowStore, cells: cells) }

        #expect(try await store.deleteUndecodableVectors(
            itemIDs: ["x", "absent", "x"], in: storage.rowStore) == 2)

        let remaining = try await storage.rowStore.query(
            table: "vectors", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(remaining.count == 6)
        #expect(Set(remaining.compactMap { $0["model_version"] }) == [
            .text("x-first"), .text("x-last"), .text("x-shadow"), .text("x-bad-payload"),
            .text("y-first"), .text("bad-y"),
        ])
    }

    @Test func noItemsDeletesNothing() async throws {
        let storage = try await openInMemoryVectorStorage()
        let store = VectorStore(storage: storage)
        try await insertRawVectorRow(into: storage.rowStore, cells: ["vector_index": .int(-1)])

        #expect(try await store.deleteUndecodableVectors(itemIDs: [], in: storage.rowStore) == 0)
        #expect(try await storage.rowStore.count(table: "vectors", where: nil) == 1)
    }

    @Test func deletesPastOneInListChunkInTheCallersTransaction() async throws {
        let storage = try await openInMemoryVectorStorage()
        let store = VectorStore(storage: storage)
        let ids = (0..<950).map { "item-\($0)" }

        let deleted = try await storage.transaction { txn in
            for id in ids {
                try await insertRawVectorRow(
                    into: txn.rowStore, cells: ["item_id": .text(id), "vector_index": .int(-1)])
            }
            try await insertRawVectorRow(into: txn.rowStore, cells: ["item_id": .text("item-0")])
            return try await store.deleteUndecodableVectors(itemIDs: ids, in: txn.rowStore)
        }

        #expect(deleted == 950)
        #expect(try await storage.rowStore.count(table: "vectors", where: nil) == 1)
    }
}
