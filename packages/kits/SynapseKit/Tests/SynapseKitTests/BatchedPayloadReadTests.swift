import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

/// `VectorStore.vectors(forItemIDs:modelID:vectorIndex:)`: the batched twin
/// of `getPayload(itemID:vectorIndex:modelID:)` (SYNAPSEKIT_INTERFACE 2.12.0).
///
/// Every test runs over a fresh on-disk SQLite store of its own. `addPayloads`
/// emits telemetry through the Intellectus singleton; that capture is
/// task-scoped, so these writes do not reach the telemetry suite's sink.
@Suite("VectorStore batched payload read", .serialized, .scratchDirectory)
struct BatchedPayloadReadTests {

    private static let now = Date(timeIntervalSince1970: 1_700_000_000)
    private static let modelID = "batched-read-model"

    private func makeStore() async throws -> VectorStore {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return VectorStore(storage: storage)
    }

    /// A distinct engram per index, so a row read back under the wrong id
    /// cannot compare equal.
    private func engram(_ i: Int) -> Engram {
        Engram(blocks: UInt64(i) &* 0x9E37_79B9_7F4A_7C15, UInt64(i), ~UInt64(i), UInt64(i) << 7)
    }

    /// Write `count` engrams (vector index 0) and, when requested, a float
    /// payload (vector index 1) for every even index. Ids are `item-<i>`.
    private func populate(_ store: VectorStore, count: Int, includeFloatRows: Bool = true) async throws -> [String] {
        var inputs: [VectorPayloadInput] = []
        var ids: [String] = []
        for i in 0..<count {
            let id = "item-\(i)"
            ids.append(id)
            inputs.append(VectorPayloadInput(
                itemID: id, vectorIndex: 0, payload: VectorPayload(engram: engram(i)),
                modelID: Self.modelID, modelVersion: "1", filedAt: Self.now))
            if includeFloatRows && i % 2 == 0 {
                inputs.append(VectorPayloadInput(
                    itemID: id, vectorIndex: 1, payload: VectorPayload(floats: [Float(i), 1, -1]),
                    modelID: Self.modelID, modelVersion: "1", filedAt: Self.now))
            }
        }
        try await store.addPayloads(inputs)
        return ids
    }

    /// 1,000 ids cross the 900-id statement bound, one id has no row: every
    /// present id round-trips to the payload `getPayload` returns, the
    /// missing id is absent, and nothing else is in the map.
    // slow: 1,000 asserted rows and the item-970 probe cross the 900-ID statement bound; ~2.2 s alone (serial runs, 2026-11-05, debug build).
    @Test func readsEveryPresentIDAcrossTheStatementBound() async throws {
        let store = try await makeStore()
        // This test reads only index 0; index selection has its own mixed-row case.
        var ids = try await populate(store, count: 1_000, includeFloatRows: false)
        ids.append("never-written")
        let read = try await store.vectors(forItemIDs: ids, modelID: Self.modelID, vectorIndex: 0)
        #expect(read.count == 1_000, "every written id, and only those, is in the map (got \(read.count))")
        #expect(read["never-written"] == nil, "an id with no row is absent")
        for i in stride(from: 0, to: 1_000, by: 97) {
            let single = try await store.getPayload(itemID: "item-\(i)", vectorIndex: 0, modelID: Self.modelID)
            #expect(read["item-\(i)"] == single, "item-\(i): the batch equals the per-id read")
            #expect(try read["item-\(i)"]?.asEngram() == engram(i), "item-\(i): the engram round-trips")
        }
    }

    /// The vector index and the model id select the rows: index 1 reads the
    /// float rows only (written for even ids), another model reads nothing.
    @Test func vectorIndexAndModelSelectTheRows() async throws {
        let store = try await makeStore()
        let ids = try await populate(store, count: 10)
        let floats = try await store.vectors(forItemIDs: ids, modelID: Self.modelID, vectorIndex: 1)
        #expect(Set(floats.keys) == Set(stride(from: 0, to: 10, by: 2).map { "item-\($0)" }))
        #expect(try floats["item-4"]?.asFloats() == [4, 1, -1])
        let other = try await store.vectors(forItemIDs: ids, modelID: "another-model", vectorIndex: 0)
        #expect(other.isEmpty, "rows under another model are never read")
    }

    /// The map is independent of the order and multiplicity of the ids, and
    /// an empty id list reads nothing.
    @Test func resultIsOrderFreeAndEmptyInputReadsNothing() async throws {
        let store = try await makeStore()
        let ids = try await populate(store, count: 20)
        let forward = try await store.vectors(forItemIDs: ids, modelID: Self.modelID, vectorIndex: 0)
        let shuffled = try await store.vectors(
            forItemIDs: ids.reversed() + ids, modelID: Self.modelID, vectorIndex: 0)
        #expect(forward == shuffled)
        let none = try await store.vectors(forItemIDs: [], modelID: Self.modelID, vectorIndex: 0)
        #expect(none.isEmpty)
    }

    /// A negative vector index is an invalid request, not an empty read.
    @Test func negativeVectorIndexIsRejected() async throws {
        let store = try await makeStore()
        await #expect(throws: SynapseKitError.self) {
            _ = try await store.vectors(forItemIDs: ["a"], modelID: Self.modelID, vectorIndex: -1)
        }
    }
}
