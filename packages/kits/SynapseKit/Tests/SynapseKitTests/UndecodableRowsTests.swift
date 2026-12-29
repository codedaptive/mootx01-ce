import Testing
import Foundation
import EngramLib
import PersistenceKit
@testable import SynapseKit

@Suite("UndecodableRows")
struct UndecodableRowsTests {

    static let zeroProbe = Engram(blocks: 0, 0, 0, 0)

    @Test(arguments: [Int64(4_294_967_296), -1])
    func undecodableRowsAreSkippedByRecovery(vectorIndex: Int64) async throws {
        let storage = try await openInMemoryVectorStorage()
        try await insertRawVectorRow(into: storage.rowStore, cells: ["item_id": .text("good")])
        try await insertRawVectorRow(
            into: storage.rowStore, cells: ["item_id": .text("bad"), "vector_index": .int(vectorIndex)])
        let store = VectorStore(storage: storage)

        let matches = try await store.findNearest(probe: Self.zeroProbe, modelID: "m", limit: 10)

        #expect(matches.map(\.itemID) == ["good"])
    }

    @Test(arguments: [Int64(4_294_967_296), -1])
    func undecodableFloatRowsAreSkippedByTheFloatLane(vectorIndex: Int64) async throws {
        let storage = try await openInMemoryVectorStorage()
        let floatCells: [String: TypedValue] = [
            "kind": .int(1), "dim": .int(4), "payload": .blob(Data(VectorPayload(floats: [1, 0, 0, 0]).bytes)),
        ]
        try await insertRawVectorRow(
            into: storage.rowStore, cells: floatCells.merging(["item_id": .text("good")]) { $1 })
        try await insertRawVectorRow(
            into: storage.rowStore,
            cells: floatCells.merging(["item_id": .text("bad"), "vector_index": .int(vectorIndex)]) { $1 })
        let store = VectorStore(storage: storage)

        let matches = try await store.findNearestFloat(probe: [1, 0, 0, 0], modelID: "m", limit: 10)

        #expect(matches.map(\.itemID) == ["good"])
    }

    @Test(.timeLimit(.minutes(1)), arguments: [
        ["kind": TypedValue.int(99)],
        ["kind": .int(2), "dim": .int(32), "scale": .null],
    ])
    func undecodablePayloadRowsAreSkippedByCommitNotifications(badCells: [String: TypedValue]) async throws {
        let storage = try await openInMemoryVectorStorage()
        try await insertRawVectorRow(into: storage.rowStore, cells: ["item_id": .text("good")])
        let store = VectorStore(storage: storage)
        #expect(try await store.findNearest(
            probe: Self.zeroProbe, modelID: "m", limit: 10).map(\.itemID) == ["good"])

        try await store.addPayloads([
            VectorPayloadInput(
                itemID: "staged", vectorIndex: 0, payload: binaryPayload(seed: 1), modelID: "m",
                modelVersion: "v1", filedAt: Date(timeIntervalSince1970: 1_700_000_000)),
        ], into: storage.rowStore)
        let receipts = InstallReceipts()
        await store._setResidentNotificationInstallProbe { receipts.accept($0) }
        let badID = UUID()
        let lateID = UUID()

        try await insertRawVectorRow(
            into: storage.rowStore,
            cells: badCells.merging(["id": .uuid(badID), "item_id": .text("bad")]) { $1 })
        try await insertRawVectorRow(
            into: storage.rowStore, cells: ["id": .uuid(lateID), "item_id": .text("late")])
        await receipts.wait(for: badID)
        await receipts.wait(for: lateID)

        let matches = try await store.findNearest(probe: Self.zeroProbe, modelID: "m", limit: 10)
        #expect(matches.map(\.itemID).sorted() == ["good", "late", "staged"])
    }

    @Test func float32RowsOfTheWrongLengthAreSkippedByTheFloatBuild() async throws {
        let storage = try await openInMemoryVectorStorage()
        let cells: [String: TypedValue] = ["kind": .int(1), "dim": .int(4)]
        try await insertRawVectorRow(into: storage.rowStore, cells: cells.merging([
            "item_id": .text("bad"), "payload": .blob(Data(VectorPayload(floats: [1, 0, 0]).bytes)),
        ]) { $1 })
        try await insertRawVectorRow(into: storage.rowStore, cells: cells.merging([
            "item_id": .text("good"), "payload": .blob(Data(VectorPayload(floats: [1, 0, 0, 0]).bytes)),
        ]) { $1 })
        let store = VectorStore(storage: storage)

        let matches = try? await store.findNearestFloat(probe: [1, 0, 0, 0], modelID: "m", limit: 10)
        #expect(matches?.map(\.itemID) == ["good"])
        #expect(await store.floatIndexResident(for: "m"))
    }

    @Test(.timeLimit(.minutes(1)))
    func float32RowsOfTheWrongLengthAreSkippedByTheNotificationPath() async throws {
        let storage = try await openInMemoryVectorStorage()
        try await insertRawVectorRow(into: storage.rowStore, cells: [
            "item_id": .text("good"), "kind": .int(1), "dim": .int(4),
            "payload": .blob(Data(VectorPayload(floats: [1, 0, 0, 0]).bytes)),
        ])
        let store = VectorStore(storage: storage)
        #expect(try await store.findNearestFloat(
            probe: [1, 0, 0, 0], modelID: "m", limit: 10).map(\.itemID) == ["good"])
        let receipts = InstallReceipts()
        await store._setResidentNotificationInstallProbe { receipts.accept($0) }
        let markerID = UUID()
        try await insertRawVectorRow(into: storage.rowStore, cells: [
            "id": .uuid(markerID), "item_id": .text("marker"),
        ])
        await receipts.wait(for: markerID)
        let badID = UUID()
        try await insertRawVectorRow(into: storage.rowStore, cells: [
            "id": .uuid(badID), "item_id": .text("bad"), "kind": .int(1), "dim": .int(4),
            "payload": .blob(Data(VectorPayload(floats: [1, 0, 0]).bytes)),
        ])
        await receipts.wait(for: badID)

        let matches = try? await store.findNearestFloat(probe: [1, 0, 0, 0], modelID: "m", limit: 10)
        #expect(matches?.map(\.itemID) == ["good"])
    }

    @Test(.timeLimit(.minutes(1)), arguments: [TypedValue.text("x"), .float(0.5)])
    func rowsWithANonIntegerGenerationAreSkippedByTheNotificationPath(generation: TypedValue) async throws {
        let storage = try await openInMemoryVectorStorage()
        try await insertRawVectorRow(into: storage.rowStore, cells: [
            "item_id": .text("good"), "kind": .int(1), "dim": .int(4),
            "payload": .blob(Data(VectorPayload(floats: [1, 0, 0, 0]).bytes)),
        ])
        let store = VectorStore(storage: storage)
        #expect(try await store.findNearestFloat(
            probe: [1, 0, 0, 0], modelID: "m", limit: 10).map(\.itemID) == ["good"])
        let receipts = InstallReceipts()
        await store._setResidentNotificationInstallProbe { receipts.accept($0) }
        let badID = UUID()
        try await insertRawVectorRow(into: storage.rowStore, cells: [
            "id": .uuid(badID), "item_id": .text("bad"), "generation": generation,
            "kind": .int(1), "dim": .int(4),
            "payload": .blob(Data(VectorPayload(floats: [1, 0, 0, 0]).bytes)),
        ])
        await receipts.wait(for: badID)

        let rows = try await storage.rowStore.query(table: "vectors", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(rows.contains { $0["id"] == .uuid(badID) && $0["generation"] == generation })
        #expect(try await store.findNearestFloat(
            probe: [1, 0, 0, 0], modelID: "m", limit: 10).map(\.itemID) == ["good"])
    }

    @Test func shortBinaryPayloadRowsAreSkippedByRecovery() async throws {
        let storage = try await openInMemoryVectorStorage()
        try await insertRawVectorRow(into: storage.rowStore, cells: ["item_id": .text("good")])
        try await insertRawVectorRow(
            into: storage.rowStore,
            cells: ["item_id": .text("bad"), "payload": .blob(Data([1, 2, 3, 4, 5]))])
        let store = VectorStore(storage: storage)

        let matches = try await store.findNearest(probe: Self.zeroProbe, modelID: "m", limit: 10)

        #expect(matches.map(\.itemID) == ["good"])
    }

    @Test func outOfRangeVectorIndexRowsAreSkippedByItemReads() async throws {
        let storage = try await openInMemoryVectorStorage()
        try await insertRawVectorRow(
            into: storage.rowStore, cells: ["item_id": .text("bad"), "vector_index": .int(4_294_967_296)])
        let store = VectorStore(storage: storage)

        #expect(try await store.vectors(forItemID: "bad").isEmpty)
    }

    @Test func deletingAnUndecodableRowLeavesTheStoreServing() async throws {
        let storage = try await openInMemoryVectorStorage()
        try await insertRawVectorRow(into: storage.rowStore, cells: ["item_id": .text("good")])
        try await insertRawVectorRow(
            into: storage.rowStore, cells: ["item_id": .text("bad"), "vector_index": .int(4_294_967_296)])
        let store = VectorStore(storage: storage)
        #expect(try await store.findNearest(
            probe: Self.zeroProbe, modelID: "m", limit: 10).map(\.itemID) == ["good"])

        #expect(try await store.deleteUndecodableVectors(itemIDs: ["good", "bad"], in: storage.rowStore) == 1)

        #expect(try await store.findNearest(
            probe: Self.zeroProbe, modelID: "m", limit: 10).map(\.itemID) == ["good"])
        #expect(try await storage.rowStore.count(table: "vectors", where: nil) == 1)
    }
}
