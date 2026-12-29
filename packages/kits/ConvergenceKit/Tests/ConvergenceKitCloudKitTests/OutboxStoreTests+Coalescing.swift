// OutboxStoreTests+Coalescing.swift
//
// Durable outbox coalescing: for one (table, rowKey) the entry with the newest
// HLC wins, and entries for different row keys coexist.
//
// Tests operate on InMemoryStorage with the ConvergenceKit side schema applied
// so they exercise OutboxStore behaviour without CloudKit or SQLite.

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

extension OutboxStoreTests {

    // MARK: - Coalescing: newest-wins by HLC

    @Test("coalescing: newer entry replaces older entry for same (table, rowKey)")
    func coalescingNewerWins() async throws {
        let storage = try await makeStorage()
        let rowKey = UUID().uuidString

        let older = makeEntry(rowKey: rowKey, event: .insert, packedHLC: 100)
        let newer = makeEntry(rowKey: rowKey, event: .update, packedHLC: 200)

        try await OutboxStore.append(entry: older, to: storage)
        try await OutboxStore.append(entry: newer, to: storage)

        // Only one entry should survive; it should be the newer one.
        let batch = try await OutboxStore.readBatch(from: storage)
        #expect(batch.count == 1)
        #expect(batch.first?.id == newer.id)
        #expect(batch.first?.event == .update)
        #expect(ordinal(of: batch.first!) == 200)
    }

    @Test("coalescing: older entry does NOT replace newer entry (stale write rejected)")
    func coalescingStaleWriteRejected() async throws {
        let storage = try await makeStorage()
        let rowKey = UUID().uuidString

        let newer = makeEntry(rowKey: rowKey, event: .update, packedHLC: 300)
        let stale = makeEntry(rowKey: rowKey, event: .insert, packedHLC: 100)

        try await OutboxStore.append(entry: newer, to: storage)
        try await OutboxStore.append(entry: stale, to: storage)   // older HLC — should be ignored

        let batch = try await OutboxStore.readBatch(from: storage)
        #expect(batch.count == 1)
        #expect(batch.first?.id == newer.id)
        #expect(batch.first?.event == .update)
        #expect(ordinal(of: batch.first!) == 300)
    }

    @Test("coalescing: entries for different rowKeys coexist")
    func coalescingDistinctRowKeys() async throws {
        let storage = try await makeStorage()
        let keyA = UUID().uuidString
        let keyB = UUID().uuidString

        try await OutboxStore.append(entry: makeEntry(rowKey: keyA, packedHLC: 10), to: storage)
        try await OutboxStore.append(entry: makeEntry(rowKey: keyB, packedHLC: 20), to: storage)

        let batch = try await OutboxStore.readBatch(from: storage)
        #expect(batch.count == 2)
        let keys = Set(batch.map { $0.rowKey })
        #expect(keys == Set([keyA, keyB]))
    }

    @Test("coalescing: delete supersedes earlier insert for same rowKey")
    func coalescingDeleteSupersedesInsert() async throws {
        let storage = try await makeStorage()
        let rowKey = UUID().uuidString

        let insert = makeEntry(rowKey: rowKey, event: .insert, packedHLC: 50)
        let delete = makeEntry(rowKey: rowKey, event: .delete, valuesData: nil, packedHLC: 75)

        try await OutboxStore.append(entry: insert, to: storage)
        try await OutboxStore.append(entry: delete, to: storage)

        let batch = try await OutboxStore.readBatch(from: storage)
        #expect(batch.count == 1)
        #expect(batch.first?.event == .delete)
    }
}
