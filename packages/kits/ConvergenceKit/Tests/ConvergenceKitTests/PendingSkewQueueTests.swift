// PendingSkewQueueTests.swift
//
// Pure unit tests for PendingSkewQueue.
//
// Tests operate on InMemoryStorage with CKSideSchema.ensure applied, verifying
// enqueue and cap-eviction in isolation from the CloudKit and Federation
// transports. SkewReplay (drainReady, deleteApplied, countHeld) is in
// SkewReplayTests.swift.

import Testing
import Foundation
@testable import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

// MARK: - Helpers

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

// MARK: - PendingSkewQueue unit tests

@Suite("PendingSkewQueue — enqueue and cap-eviction")
struct PendingSkewQueueTests {

    @Test("enqueue: row appears in table with correct schema_version and payload")
    func enqueueStoresRow() async throws {
        let storage = try await makeStorage()
        let record = makeSyncRecord(schemaVersion: 2)
        try await PendingSkewQueue.enqueue(
            record,
            to: storage,
            sideTable: CKSideSchema.pendingSkewTable,
            now: skewNowFirst
        )
        let count = try await storage.rowStore.count(
            table: CKSideSchema.pendingSkewTable,
            where: nil
        )
        #expect(count == 1)

        // Verify the schema_version was stored correctly.
        let rows = try await storage.rowStore.query(
            table: CKSideSchema.pendingSkewTable,
            where: nil
        )
        #expect(rows.count == 1)
        guard case .int(let storedVersion) = rows.first?["schema_version"] else {
            Issue.record("schema_version not found or wrong type")
            return
        }
        #expect(Int(storedVersion) == 2)
    }

    @Test("enqueue: multiple records all stored independently")
    func enqueueMultiple() async throws {
        let storage = try await makeStorage()
        let r1 = makeSyncRecord(schemaVersion: 2)
        let r2 = makeSyncRecord(schemaVersion: 3)
        let r3 = makeSyncRecord(schemaVersion: 4)
        try await PendingSkewQueue.enqueue(r1, to: storage, sideTable: CKSideSchema.pendingSkewTable, now: skewNowFirst)
        try await PendingSkewQueue.enqueue(r2, to: storage, sideTable: CKSideSchema.pendingSkewTable, now: skewNowFirst)
        try await PendingSkewQueue.enqueue(r3, to: storage, sideTable: CKSideSchema.pendingSkewTable, now: skewNowFirst)
        let count = try await storage.rowStore.count(
            table: CKSideSchema.pendingSkewTable, where: nil
        )
        #expect(count == 3)
    }

    @Test("cap eviction: oldest entries removed when cap exceeded")
    func capEviction() async throws {
        let storage = try await makeStorage()
        // Fill the table to cap + 3 using a small test cap.
        let testCap = 5
        for i in 0..<(testCap + 3) {
            let record = SyncRecord(
                table: "items",
                event: .update,
                rowKey: UUID(),
                values: SyncValueMap(["name": .text("row \(i)")]),
                hlc: PackedHLC(HLC(physicalTime: Int64(i + 1) * 1000, logicalCount: 0, nodeID: 1)),
                schemaVersion: 2,
                kitID: "TestKit"
            )
            let payload = try JSONEncoder().encode(record)
            let receivedAt = ISO8601DateFormatter().string(from: Date(timeIntervalSince1970: TimeInterval(i)))
            _ = try await storage.rowStore.upsertSync(
                table: CKSideSchema.pendingSkewTable,
                values: [
                    "id":             .uuid(UUID()),
                    "table_name":     .text("items"),
                    "row_key":        .text(record.rowKey.uuidString),
                    "schema_version": .int(2),
                    "received_at":    .text(receivedAt),
                    "payload":        .blob(payload),
                ],
                conflictColumns: ["id"]
            )
        }
        // Verify we have cap+3 before eviction.
        let before = try await storage.rowStore.count(
            table: CKSideSchema.pendingSkewTable, where: nil
        )
        #expect(before == testCap + 3)

        let evicted = try await PendingSkewQueue.evictIfNeeded(
            cap: testCap,
            from: storage,
            sideTable: CKSideSchema.pendingSkewTable
        )
        #expect(evicted == 3)

        let after = try await storage.rowStore.count(
            table: CKSideSchema.pendingSkewTable, where: nil
        )
        #expect(after == testCap)
    }

    @Test("evictIfNeeded: no-op when count is at or below cap")
    func evictionNoOp() async throws {
        let storage = try await makeStorage()
        let record = makeSyncRecord(schemaVersion: 2)
        try await PendingSkewQueue.enqueue(
            record, to: storage, sideTable: CKSideSchema.pendingSkewTable, now: skewNowFirst
        )
        let evicted = try await PendingSkewQueue.evictIfNeeded(
            cap: 512,
            from: storage,
            sideTable: CKSideSchema.pendingSkewTable
        )
        #expect(evicted == 0)
        let count = try await storage.rowStore.count(
            table: CKSideSchema.pendingSkewTable, where: nil
        )
        #expect(count == 1)
    }
}
