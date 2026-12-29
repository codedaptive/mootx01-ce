// OutboxStoreParkedTests.swift
//
// Tests for OutboxStore.park(id:from:), the parkedEntries() diagnostic accessor,
// and the readBatch skip-parked-entries guarantee that PushCycle relies on when it
// parks the permanent failures PushResults.process returns.

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

// MARK: - Shared test storage

private func makeStorage() async throws -> any Storage {
    let storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .inMemory
    ))
    try await storage.open(schema: SchemaDeclaration(
        kitID: "TestApp",
        version: 1,
        tables: [
            TableDeclaration(
                name: "items",
                columns: [.uuid("id"), .text("name")],
                primaryKey: ["id"]
            )
        ]
    ))
    try await CKSideSchema.ensure(storage: storage)
    return storage
}

private func makeEntry(packedHLC: Int64 = 1_000) -> OutboxEntry {
    // packedHLC is a plain logical ordinal for test convenience, wrapped into a full-width
    // HLC.wireBytes.
    let hlc = HLC(physicalTime: packedHLC, logicalCount: 0, nodeID: 1)
    return OutboxEntry(
        id: UUID(),
        tableName: "items",
        rowKey: UUID().uuidString,
        event: .insert,
        valuesData: nil,
        hlcWireBytes: Data(hlc.wireBytes),
        enqueuedAt: ISO8601DateFormatter().string(from: Date())
    )
}

// MARK: - OutboxStore.park + readBatch skip-parked

@Suite("OutboxStore — parked-entry skip and diagnostics")
struct OutboxStoreParkedTests {

    @Test("park(id:) excludes entry from future readBatch")
    func parkedEntrySkippedByReadBatch() async throws {
        let storage = try await makeStorage()
        let entryA = makeEntry(packedHLC: 10)
        let entryB = makeEntry(packedHLC: 20)

        try await OutboxStore.append(entry: entryA, to: storage)
        try await OutboxStore.append(entry: entryB, to: storage)

        // Park entryA (permanent failure simulation).
        try await OutboxStore.park(id: entryA.id, from: storage)

        let batch = try await OutboxStore.readBatch(from: storage)
        #expect(batch.count == 1)
        #expect(batch.first?.id == entryB.id,
                "parked entryA must not appear in readBatch")
    }

    @Test("parkedEntries() returns only parked entries")
    func parkedEntriesDiagnosticAccessor() async throws {
        let storage = try await makeStorage()
        let live = makeEntry(packedHLC: 1)
        let parked = makeEntry(packedHLC: 2)

        try await OutboxStore.append(entry: live, to: storage)
        try await OutboxStore.append(entry: parked, to: storage)
        try await OutboxStore.park(id: parked.id, from: storage)

        let parkedList = try await OutboxStore.parkedEntries(from: storage)
        #expect(parkedList.count == 1)
        #expect(parkedList.first?.id == parked.id)
        #expect(parkedList.first?.isParked == true)
    }

    @Test("parkedEntries() is empty when no entries are parked")
    func parkedEntriesEmptyWhenNoneParked() async throws {
        let storage = try await makeStorage()
        let entry = makeEntry()
        try await OutboxStore.append(entry: entry, to: storage)

        let parkedList = try await OutboxStore.parkedEntries(from: storage)
        #expect(parkedList.isEmpty)
    }

    @Test("park is idempotent: parking already-parked entry does not throw")
    func parkIdempotent() async throws {
        let storage = try await makeStorage()
        let entry = makeEntry()
        try await OutboxStore.append(entry: entry, to: storage)

        try await OutboxStore.park(id: entry.id, from: storage)
        try await OutboxStore.park(id: entry.id, from: storage) // second call must not throw

        let parkedList = try await OutboxStore.parkedEntries(from: storage)
        #expect(parkedList.count == 1)
    }
}
