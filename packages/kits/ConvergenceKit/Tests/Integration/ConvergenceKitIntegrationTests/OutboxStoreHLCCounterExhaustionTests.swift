import Foundation
import Testing
@testable import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

@Suite struct OutboxStoreHLCCounterExhaustionTests {
    @Test func remintRefusalPreservesEntry() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id")], primaryKey: ["id"])
        ]))
        try await CKSideSchema.ensure(storage: storage)
        let entry = OutboxEntry(
            id: UUID(), tableName: "items", rowKey: UUID().uuidString, event: .insert,
            valuesData: nil,
            hlcWireBytes: Data(HLC(physicalTime: 100, logicalCount: 0, nodeID: 1).wireBytes),
            enqueuedAt: "2026-01-01T00:00:00Z")
        try await OutboxStore.append(entry: entry, to: storage)
        #expect(try await OutboxStore.readBatch(from: storage).count == 1)

        do {
            try await OutboxStore.remintAll(
                from: storage,
                generator: HLCGenerator(nodeID: 1, lastPhysical: .max, lastLogical: .max),
                nowMillis: 100)
            Issue.record("exhausted remint must throw")
        } catch {
            #expect(error as? SyncError == .hlcCounterExhausted)
        }
        let remaining = try await OutboxStore.readBatch(from: storage)
        #expect(remaining.count == 1)
        #expect(remaining.first?.id == entry.id)
        #expect(remaining.first?.hlcWireBytes == entry.hlcWireBytes)
        await storage.close()
    }

    @Test func remintRefusalKeepsEarlierRemintAndLaterEntry() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id")], primaryKey: ["id"])
        ]))
        try await CKSideSchema.ensure(storage: storage)
        let first = OutboxEntry(
            id: UUID(), tableName: "items", rowKey: UUID().uuidString, event: .insert,
            valuesData: nil,
            hlcWireBytes: Data(HLC(physicalTime: 100, logicalCount: 0, nodeID: 1).wireBytes),
            enqueuedAt: "2026-01-01T00:00:00Z")
        let second = OutboxEntry(
            id: UUID(), tableName: "items", rowKey: UUID().uuidString, event: .insert,
            valuesData: nil,
            hlcWireBytes: Data(HLC(physicalTime: 200, logicalCount: 0, nodeID: 1).wireBytes),
            enqueuedAt: "2026-01-01T00:00:00Z")
        try await OutboxStore.append(entry: second, to: storage)
        try await OutboxStore.append(entry: first, to: storage)

        do {
            try await OutboxStore.remintAll(
                from: storage,
                generator: HLCGenerator(nodeID: 1, lastPhysical: .max, lastLogical: Int32.max - 1),
                nowMillis: 1_000)
            Issue.record("exhausted remint must throw")
        } catch {
            #expect(error as? SyncError == .hlcCounterExhausted)
        }
        let remaining = try await OutboxStore.readBatch(from: storage)
        #expect(remaining.count == 2)
        #expect(!remaining.contains { $0.id == first.id })
        let reminted = try #require(remaining.first { $0.tableName == first.tableName && $0.rowKey == first.rowKey })
        #expect(reminted.hlcWireBytes == Data(HLC(physicalTime: .max, logicalCount: .max, nodeID: 1).wireBytes))
        let untouched = try #require(remaining.first { $0.id == second.id })
        #expect(untouched.hlcWireBytes == second.hlcWireBytes)
        await storage.close()
    }
}
