// OutboxStoreTests.swift
//
// Durable outbox tests: durability, confirmation, drain-on-enable,
// and push-failure-keeps-outbox. The coalescing tests are in
// OutboxStoreTests+Coalescing.swift.
//
// Tests operate on InMemoryStorage with the ConvergenceKit side schema applied
// so they exercise OutboxStore behaviour without CloudKit; the SQLite UUID
// decode test opens SQLiteStorage.
//
// Push-failure-keeps-outbox is tested at the OutboxStore level, not at the CKDatabase
// transport level. The test checks the read-without-consume contract.

import Testing
import Foundation
@testable import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes

// MARK: - Helpers

private func makeStorage() async throws -> any Storage {
    let storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .inMemory
    ))
    // Open with a minimal application schema (the side tables are added by
    // CKSideSchema.ensure below, not by the application schema).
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
    // Ensure the ConvergenceKit side tables (_ck_sync_meta, _ck_outbox).
    try await CKSideSchema.ensure(storage: storage)
    return storage
}

private func makeEntry(
    tableName: String = "items",
    rowKey: String = UUID().uuidString,
    event: SyncEventKind = .insert,
    valuesData: Data? = nil,
    packedHLC: Int64 = 1_000
) -> OutboxEntry {
    // packedHLC is a plain logical ordinal for test convenience. It is wrapped into a
    // full-width HLC.wireBytes, and ordinal(of:) below inverts that for assertions.
    let hlc = HLC(physicalTime: packedHLC, logicalCount: 0, nodeID: 1)
    return OutboxEntry(
        id: UUID(),
        tableName: tableName,
        rowKey: rowKey,
        event: event,
        valuesData: valuesData,
        hlcWireBytes: Data(hlc.wireBytes),
        enqueuedAt: ISO8601DateFormatter().string(from: Date())
    )
}

/// Inverse of `makeEntry`'s `packedHLC` convenience: decodes an entry's wire-format HLC
/// back to the physicalTime ordinal used to construct it.
private func ordinal(of entry: OutboxEntry) -> Int64 {
    (try? HLC(wireBytes: [UInt8](entry.hlcWireBytes)))?.physicalTime ?? -1
}

// MARK: - Suite

@Suite("OutboxStore — durable outbound queue")
struct OutboxStoreTests {

    // MARK: - Durability across store instance reopen

    @Test("entries survive OutboxStore reopen (stateless store, shared storage)")
    func durabilityAcrossReopen() async throws {
        let storage = try await makeStorage()
        let rowKey = UUID().uuidString
        let entry = makeEntry(rowKey: rowKey, packedHLC: 500)

        try await OutboxStore.append(entry: entry, to: storage)

        // Simulate "reopen": OutboxStore is stateless; reading from the same
        // storage instance in a fresh call must return the appended entry.
        let batch = try await OutboxStore.readBatch(from: storage)
        #expect(batch.count == 1)
        #expect(batch.first?.id == entry.id)
        #expect(batch.first?.rowKey == rowKey)
        #expect(batch.first?.tableName == "items")
    }

    @Test("SQLite decodes outbox UUIDs after application schema opens first")
    func sqliteApplicationThenSideSchemaRoundTrip() async throws {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("convergence-outbox-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(
                url: directory.appendingPathComponent("estate.sqlite"),
                busyTimeout: 5.0
            )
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

        let entries = [
            makeEntry(rowKey: UUID().uuidString, packedHLC: 100),
            makeEntry(rowKey: UUID().uuidString, packedHLC: 200),
            makeEntry(rowKey: UUID().uuidString, packedHLC: 300),
        ]
        for entry in entries {
            try await OutboxStore.append(entry: entry, to: storage)
        }

        let batch = try await OutboxStore.readBatch(from: storage)
        #expect(batch.count == entries.count)
        #expect(Set(batch.map(\.id)) == Set(entries.map(\.id)))

        await storage.close()
    }

    // MARK: - Confirm removes only confirmed entries

    @Test("confirm removes only confirmed IDs, leaving others intact")
    func confirmRemovesOnlyConfirmed() async throws {
        let storage = try await makeStorage()
        let entryA = makeEntry(rowKey: UUID().uuidString, packedHLC: 1)
        let entryB = makeEntry(rowKey: UUID().uuidString, packedHLC: 2)
        let entryC = makeEntry(rowKey: UUID().uuidString, packedHLC: 3)

        try await OutboxStore.append(entry: entryA, to: storage)
        try await OutboxStore.append(entry: entryB, to: storage)
        try await OutboxStore.append(entry: entryC, to: storage)

        // Confirm only A and C.
        try await OutboxStore.confirm(ids: [entryA.id, entryC.id], from: storage)

        let remaining = try await OutboxStore.readBatch(from: storage)
        #expect(remaining.count == 1)
        #expect(remaining.first?.id == entryB.id)
    }

    @Test("confirm with empty list is a no-op")
    func confirmEmptyListIsNoOp() async throws {
        let storage = try await makeStorage()
        let entry = makeEntry()
        try await OutboxStore.append(entry: entry, to: storage)

        try await OutboxStore.confirm(ids: [], from: storage)

        let batch = try await OutboxStore.readBatch(from: storage)
        #expect(batch.count == 1)
    }

    // MARK: - Drain on enable

    @Test("drainLeftovers returns all pending entries")
    func drainLeftoversReturnsAllEntries() async throws {
        let storage = try await makeStorage()

        for _ in 0..<5 {
            try await OutboxStore.append(entry: makeEntry(rowKey: UUID().uuidString, packedHLC: Int64.random(in: 1...10000)), to: storage)
        }

        let leftovers = try await OutboxStore.drainLeftovers(from: storage)
        #expect(leftovers.count == 5)
    }

    @Test("drainLeftovers returns empty when outbox is empty")
    func drainLeftoversEmptyOutbox() async throws {
        let storage = try await makeStorage()
        let leftovers = try await OutboxStore.drainLeftovers(from: storage)
        #expect(leftovers.isEmpty)
    }

    // MARK: - Push-failure-keeps-outbox

    @Test("readBatch does not remove entries (entries survive simulated push failure)")
    func pushFailureKeepsOutbox() async throws {
        let storage = try await makeStorage()
        let entryA = makeEntry(rowKey: UUID().uuidString, packedHLC: 10)
        let entryB = makeEntry(rowKey: UUID().uuidString, packedHLC: 20)

        try await OutboxStore.append(entry: entryA, to: storage)
        try await OutboxStore.append(entry: entryB, to: storage)

        // Read the batch (simulating the read before a push attempt).
        let batchBeforePush = try await OutboxStore.readBatch(from: storage)
        #expect(batchBeforePush.count == 2)

        // Simulate transport failure: do NOT call confirm(). Entries must survive.
        let batchAfterFailure = try await OutboxStore.readBatch(from: storage)
        #expect(batchAfterFailure.count == 2,
                "entries must survive a push cycle that did not call confirm()")

        let ids = Set(batchAfterFailure.map { $0.id })
        #expect(ids.contains(entryA.id))
        #expect(ids.contains(entryB.id))
    }

    // MARK: - Schema consolidation (B-12)

    @Test("ensure is idempotent: calling twice does not fail or duplicate tables")
    func ensureIsIdempotent() async throws {
        let storage = try await makeStorage()
        // ensure was already called in makeStorage(); a second call must succeed.
        try await CKSideSchema.ensure(storage: storage)

        // Side tables must be queryable after double-ensure.
        let batch = try await OutboxStore.readBatch(from: storage)
        #expect(batch.isEmpty)
    }

    @Test("outbox entries read back with correct field values")
    func outboxEntryRoundTrip() async throws {
        let storage = try await makeStorage()
        let rowID = UUID()
        let valuesData = try JSONEncoder().encode(
            SyncValueMap(["id": .uuid(rowID), "name": .text("hello")])
        )
        let entry = OutboxEntry(
            id: UUID(),
            tableName: "items",
            rowKey: rowID.uuidString,
            event: .insert,
            valuesData: valuesData,
            hlcWireBytes: Data(HLC(physicalTime: 42, logicalCount: 0, nodeID: 1).wireBytes),
            enqueuedAt: "2026-07-16T00:00:00Z"
        )

        try await OutboxStore.append(entry: entry, to: storage)

        let batch = try await OutboxStore.readBatch(from: storage)
        let recovered = try #require(batch.first)

        #expect(recovered.id == entry.id)
        #expect(recovered.tableName == "items")
        #expect(recovered.rowKey == rowID.uuidString)
        #expect(recovered.event == .insert)
        #expect(ordinal(of: recovered) == 42)
        #expect(recovered.enqueuedAt == "2026-07-16T00:00:00Z")
        #expect(recovered.valuesData != nil)

        // Verify the round-tripped values decode correctly.
        let decodedMap = try JSONDecoder().decode(SyncValueMap.self, from: recovered.valuesData!)
        let typedValues = decodedMap.asTypedValues
        #expect(typedValues["name"] == .text("hello"))
    }
}
