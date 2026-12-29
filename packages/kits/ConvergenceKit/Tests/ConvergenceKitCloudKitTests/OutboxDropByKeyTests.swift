// OutboxDropByKeyTests.swift
//
// `OutboxStore.deleteEntries(tableName:rowKeys:in:)` drops the queued outbound
// entries of `_ck_outbox` for one application table and a set of row keys,
// inside the caller's transaction. A consumer erasing a row can drop its
// queued payloads in the same transaction as the row.
//
// The gates pin: only the named (table, key) pairs go; a rolled-back
// transaction keeps them; parked entries go too; unknown keys and an empty
// list drop nothing (an empty list touches no storage); a key stored in
// either port's spelling matches (Swift stores uppercase, Rust lowercase);
// more keys than one `InList` chunk (900 values) are all dropped; and a
// storage error reaches the caller unchanged.
//
// Federation twins: `FedDropByKeyTests`. Rust twins carry the same names in
// snake_case.

import Testing
import Foundation
@testable import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

// MARK: - Helpers

/// InMemory storage with an `items` table and the CloudKit side schema.
private func makeStorage() async throws -> any Storage {
    let storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .inMemory
    ))
    try await storage.open(schema: SchemaDeclaration(
        kitID: "TestApp",
        version: 1,
        tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("name")], primaryKey: ["id"]),
        ]
    ))
    try await CKSideSchema.ensure(storage: storage)
    return storage
}

/// An outbox entry for (`tableName`, `rowKey`), with `rowKey` stored exactly as given.
private func makeEntry(tableName: String, rowKey: String, time: Int64 = 1_000) -> OutboxEntry {
    let hlc = HLC(physicalTime: time, logicalCount: 0, nodeID: 1)
    return OutboxEntry(
        id: UUID(),
        tableName: tableName,
        rowKey: rowKey,
        event: .update,
        valuesData: nil,
        hlcWireBytes: Data(hlc.wireBytes),
        enqueuedAt: "2026-01-01T00:00:00Z"
    )
}

/// Every (table_name, row_key) pair left in `_ck_outbox`, parked or not.
private func remainingPairs(_ storage: any Storage) async throws -> Set<String> {
    let rows = try await storage.rowStore.query(table: CKSideSchema.outboxTable, where: nil)
    return Set(rows.compactMap { row -> String? in
        guard case .text(let table) = row["table_name"], case .text(let key) = row["row_key"] else { return nil }
        return "\(table)/\(key)"
    })
}

/// The error a transaction block throws to force a rollback.
private struct ForcedRollback: Error {}

// MARK: - Suite

@Suite("OutboxStore.deleteEntries drops queued entries by (table, row keys) in the caller's transaction")
struct OutboxDropByKeyTests {

    @Test("only the given keys of the given table are dropped")
    func dropByKeyDropsOnlyTheGivenKeys() async throws {
        let storage = try await makeStorage()
        let k1 = UUID(), k2 = UUID(), k3 = UUID()
        for (table, key) in [("items", k1), ("items", k2), ("items", k3), ("other", k1)] {
            try await OutboxStore.append(entry: makeEntry(tableName: table, rowKey: key.uuidString), to: storage)
        }

        let dropped = try await storage.transaction { txn in
            try await OutboxStore.deleteEntries(tableName: "items", rowKeys: [k1, k2], in: txn)
        }

        #expect(dropped == 2)
        #expect(try await remainingPairs(storage) == ["items/\(k3.uuidString)", "other/\(k1.uuidString)"])
    }

    @Test("a rolled-back transaction keeps the entries")
    func dropByKeyRollbackKeepsEntries() async throws {
        let storage = try await makeStorage()
        let k1 = UUID(), k2 = UUID()
        try await OutboxStore.append(entry: makeEntry(tableName: "items", rowKey: k1.uuidString), to: storage)
        try await OutboxStore.append(entry: makeEntry(tableName: "items", rowKey: k2.uuidString), to: storage)

        do {
            try await storage.transaction { txn in
                let dropped = try await OutboxStore.deleteEntries(tableName: "items", rowKeys: [k1, k2], in: txn)
                #expect(dropped == 2, "the drop runs inside the block before the rollback")
                throw ForcedRollback()
            }
            Issue.record("the transaction block was expected to throw")
        } catch is ForcedRollback {}

        #expect(try await remainingPairs(storage) == ["items/\(k1.uuidString)", "items/\(k2.uuidString)"])
    }

    @Test("a parked entry is dropped as well")
    func dropByKeyDropsParkedEntry() async throws {
        let storage = try await makeStorage()
        let k1 = UUID()
        let entry = makeEntry(tableName: "items", rowKey: k1.uuidString)
        try await OutboxStore.append(entry: entry, to: storage)
        try await OutboxStore.park(id: entry.id, from: storage)
        #expect(try await OutboxStore.parkedEntries(from: storage).count == 1, "precondition: the entry is parked")

        let dropped = try await storage.transaction { txn in
            try await OutboxStore.deleteEntries(tableName: "items", rowKeys: [k1], in: txn)
        }

        #expect(dropped == 1)
        #expect(try await OutboxStore.parkedEntries(from: storage).isEmpty)
        #expect(try await remainingPairs(storage).isEmpty)
    }

    @Test("unknown keys drop nothing, and an empty key list touches no storage")
    func dropByKeyUnknownKeysDropZero() async throws {
        let storage = try await makeStorage()
        let k1 = UUID()
        try await OutboxStore.append(entry: makeEntry(tableName: "items", rowKey: k1.uuidString), to: storage)

        let unknown = try await storage.transaction { txn in
            try await OutboxStore.deleteEntries(tableName: "items", rowKeys: [UUID()], in: txn)
        }
        #expect(unknown == 0)

        let probe = CloudKitRowOpProbeStorage(base: storage)
        let empty = try await probe.transaction { txn in
            try await OutboxStore.deleteEntries(tableName: "items", rowKeys: [], in: txn)
        }
        #expect(empty == 0)
        #expect(probe.log.calls.isEmpty, "an empty key list reaches no row operation: \(probe.log.calls)")

        #expect(try await remainingPairs(storage) == ["items/\(k1.uuidString)"])
    }

    @Test("a row key stored in the lowercase spelling matches")
    func dropByKeyMatchesEitherSpelling() async throws {
        let storage = try await makeStorage()
        let k1 = UUID()
        try await OutboxStore.append(
            entry: makeEntry(tableName: "items", rowKey: k1.uuidString.lowercased()), to: storage)

        let dropped = try await storage.transaction { txn in
            try await OutboxStore.deleteEntries(tableName: "items", rowKeys: [k1], in: txn)
        }

        #expect(dropped == 1)
        #expect(try await remainingPairs(storage).isEmpty)
    }

    @Test("more keys than one IN-list chunk are all dropped")
    func dropByKeyCoversMoreThanOneChunk() async throws {
        let storage = try await makeStorage()
        // 460 keys give 920 spellings, more than one 900-value chunk.
        // Seed the appended row shape directly: this gate exercises chunked deletion,
        // not append's fence checks or coalescing.
        let keys = (0..<460).map { _ in UUID() }
        try await storage.transaction(isolation: .serializable) { txn in
            for key in keys {
                let entry = makeEntry(tableName: "items", rowKey: key.uuidString)
                _ = try await txn.rowStore.insert(table: CKSideSchema.outboxTable, values: [
                    "id": .uuid(entry.id),
                    "table_name": .text(entry.tableName),
                    "row_key": .text(entry.rowKey),
                    "event": .text(entry.event.rawValue),
                    "hlc_wire": .blob(entry.hlcWireBytes),
                    "enqueued_at": .text(entry.enqueuedAt),
                    "retry_count": .int(Int64(entry.retryCount)),
                    "is_parked": .int(entry.isParked ? 1 : 0),
                ])
            }
        }

        let dropped = try await storage.transaction { txn in
            try await OutboxStore.deleteEntries(tableName: "items", rowKeys: keys, in: txn)
        }

        #expect(dropped == 460)
        #expect(try await storage.rowStore.count(table: CKSideSchema.outboxTable, where: nil) == 0)
    }

    @Test("a storage error reaches the caller unchanged")
    func dropByKeyStorageErrorPropagates() async throws {
        let storage = try await makeStorage()
        let k1 = UUID()
        try await OutboxStore.append(entry: makeEntry(tableName: "items", rowKey: k1.uuidString), to: storage)
        let probe = CloudKitRowOpProbeStorage(
            base: storage, refusing: [.init(table: CKSideSchema.outboxTable, op: .deleteSync)])

        do {
            _ = try await probe.transaction { txn in
                try await OutboxStore.deleteEntries(tableName: "items", rowKeys: [k1], in: txn)
            }
            Issue.record("deleteEntries was expected to throw the probe's refusal")
        } catch let error as StorageError {
            guard case .invalidQuery(let detail) = error else {
                Issue.record("expected StorageError.invalidQuery, got \(error)")
                return
            }
            #expect(detail == CloudKitRowOpProbeStorage.refusalDetail)
        }
        #expect(try await remainingPairs(storage) == ["items/\(k1.uuidString)"])
    }
}
