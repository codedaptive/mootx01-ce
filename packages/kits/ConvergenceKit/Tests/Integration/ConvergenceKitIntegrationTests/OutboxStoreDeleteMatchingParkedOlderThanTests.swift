import Foundation
import Testing
@testable import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

@Suite struct OutboxStoreDeleteMatchingParkedOlderThanTests {
    @Test("only matching parked entries strictly older than the bound are deleted", arguments: [
        (time: Int64(500), parked: true, matching: true, malformed: false, deleted: 1, kept: false),
        (time: Int64(1000), parked: true, matching: true, malformed: false, deleted: 0, kept: true),
        (time: Int64(1500), parked: true, matching: true, malformed: false, deleted: 0, kept: true),
        (time: Int64(500), parked: false, matching: true, malformed: false, deleted: 0, kept: true),
        (time: Int64(500), parked: true, matching: false, malformed: false, deleted: 0, kept: true),
        (time: Int64(500), parked: true, matching: true, malformed: true, deleted: 0, kept: true),
    ])
    func deleteMatchingParkedOlderThan(
        testCase: (time: Int64, parked: Bool, matching: Bool, malformed: Bool, deleted: Int, kept: Bool)
    ) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: SchemaDeclaration(kitID: "TestApp", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("name")], primaryKey: ["id"])
        ]))
        try await CKSideSchema.ensure(storage: storage)
        let rowKey = UUID().uuidString
        let entry = OutboxEntry(
            id: UUID(), tableName: "items", rowKey: rowKey, event: .update, valuesData: nil,
            hlcWireBytes: Data(HLC(physicalTime: testCase.time, logicalCount: 0, nodeID: 1).wireBytes),
            enqueuedAt: "2026-01-01T00:00:00Z")
        try await OutboxStore.append(entry: entry, to: storage)
        if testCase.parked {
            try await OutboxStore.park(id: entry.id, from: storage)
        }
        if testCase.malformed {
            _ = try await storage.rowStore.update(table: CKSideSchema.outboxTable, values: ["hlc_wire": .blob(Data([0]))], where: .eq(Column(table: CKSideSchema.outboxTable, name: "id"), .uuid(entry.id)))
        }
        let before = try await OutboxStore.parkedEntries(from: storage) + OutboxStore.readBatch(from: storage)
        let seeded = try #require(before.first { $0.id == entry.id })
        try #require(seeded.isParked == testCase.parked)

        let deleted = try await OutboxStore.deleteMatchingParked(
            tableName: "items", rowKey: testCase.matching ? rowKey : UUID().uuidString,
            olderThan: HLC(physicalTime: 1000, logicalCount: 0, nodeID: 1), from: storage)

        let after = try await OutboxStore.parkedEntries(from: storage) + OutboxStore.readBatch(from: storage)
        #expect(deleted == testCase.deleted)
        #expect(after.contains { $0.id == entry.id } == testCase.kept)
    }
}
