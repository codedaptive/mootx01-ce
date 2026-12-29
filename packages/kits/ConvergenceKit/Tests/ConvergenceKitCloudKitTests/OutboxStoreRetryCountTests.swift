// OutboxStoreRetryCountTests.swift
//
// Tests for OutboxStore.incrementRetryCount(id:from:), the mutation
// PushCycle applies to each retryIDs entry that PushResults.process returns.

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

// MARK: - OutboxStore.incrementRetryCount

@Suite("OutboxStore — retry count increment")
struct OutboxStoreRetryCountTests {

    @Test("incrementRetryCount increases retryCount by 1")
    func incrementOnce() async throws {
        let storage = try await makeStorage()
        let entry = makeEntry()
        try await OutboxStore.append(entry: entry, to: storage)

        try await OutboxStore.incrementRetryCount(id: entry.id, from: storage)

        let batch = try await OutboxStore.readBatch(from: storage)
        let updated = try #require(batch.first)
        #expect(updated.retryCount == 1)
    }

    @Test("incrementRetryCount accumulates across multiple calls")
    func incrementMultiple() async throws {
        let storage = try await makeStorage()
        let entry = makeEntry()
        try await OutboxStore.append(entry: entry, to: storage)

        for _ in 0..<5 {
            try await OutboxStore.incrementRetryCount(id: entry.id, from: storage)
        }

        let batch = try await OutboxStore.readBatch(from: storage)
        let updated = try #require(batch.first)
        #expect(updated.retryCount == 5)
    }

    @Test("incrementRetryCount on non-existent id is a no-op (no crash)")
    func incrementUnknownIdNoOp() async throws {
        let storage = try await makeStorage()
        // Should not throw — a missing entry is silently ignored.
        try await OutboxStore.incrementRetryCount(id: UUID(), from: storage)
    }

    @Test("new entry starts with retryCount 0")
    func newEntryHasZeroRetryCount() async throws {
        let storage = try await makeStorage()
        let entry = makeEntry()
        try await OutboxStore.append(entry: entry, to: storage)

        let batch = try await OutboxStore.readBatch(from: storage)
        #expect(batch.first?.retryCount == 0)
    }

    @Test("incrementRetryCount does not affect other entries")
    func incrementDoesNotAffectOtherEntries() async throws {
        let storage = try await makeStorage()
        let entryA = makeEntry(packedHLC: 10)
        let entryB = makeEntry(packedHLC: 20)

        try await OutboxStore.append(entry: entryA, to: storage)
        try await OutboxStore.append(entry: entryB, to: storage)

        try await OutboxStore.incrementRetryCount(id: entryA.id, from: storage)

        let batch = try await OutboxStore.readBatch(from: storage)
        let a = try #require(batch.first(where: { $0.id == entryA.id }))
        let b = try #require(batch.first(where: { $0.id == entryB.id }))

        #expect(a.retryCount == 1)
        #expect(b.retryCount == 0)
    }
}
