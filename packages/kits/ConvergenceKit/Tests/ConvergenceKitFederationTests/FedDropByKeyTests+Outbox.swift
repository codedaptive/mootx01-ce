// FedDropByKeyTests+Outbox.swift: drop-by-key tests of the _fed_outbox drop.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

extension FedDropByKeyTests {

    // MARK: _fed_outbox

    @Test("outbox: only the given keys of the given table are dropped")
    func dropByKeyDropsOnlyTheGivenKeys() async throws {
        let storage = try await makeStorage()
        let k1 = UUID(), k2 = UUID(), k3 = UUID()
        for (table, key) in [("items", k1), ("items", k2), ("items", k3), ("other", k1)] {
            try await queue(storage, tableName: table, rowKey: key.uuidString)
        }

        let dropped = try await storage.transaction { txn in
            try await FedOutboxStore.deleteEntries(
                tableName: "items", rowKeys: [k1, k2], in: txn, table: FederationSyncEngine.outboxTable)
        }

        #expect(dropped == 2)
        #expect(try await pairs(storage, in: FederationSyncEngine.outboxTable)
                == ["items/\(k3.uuidString)", "other/\(k1.uuidString)"].sorted())
    }

    @Test("outbox: a rolled-back transaction keeps the entries")
    func dropByKeyRollbackKeepsEntries() async throws {
        let storage = try await makeStorage()
        let k1 = UUID(), k2 = UUID()
        try await queue(storage, tableName: "items", rowKey: k1.uuidString)
        try await queue(storage, tableName: "items", rowKey: k2.uuidString)

        do {
            try await storage.transaction { txn in
                let dropped = try await FedOutboxStore.deleteEntries(
                    tableName: "items", rowKeys: [k1, k2], in: txn, table: FederationSyncEngine.outboxTable)
                #expect(dropped == 2, "the drop runs inside the block before the rollback")
                throw ForcedRollback()
            }
            Issue.record("the transaction block was expected to throw")
        } catch is ForcedRollback {}

        #expect(try await pairs(storage, in: FederationSyncEngine.outboxTable)
                == ["items/\(k1.uuidString)", "items/\(k2.uuidString)"].sorted())
    }

    @Test("outbox: unknown keys drop nothing, and an empty key list touches no storage")
    func dropByKeyUnknownKeysDropZero() async throws {
        let storage = try await makeStorage()
        let k1 = UUID()
        try await queue(storage, tableName: "items", rowKey: k1.uuidString)

        let unknown = try await storage.transaction { txn in
            try await FedOutboxStore.deleteEntries(
                tableName: "items", rowKeys: [UUID()], in: txn, table: FederationSyncEngine.outboxTable)
        }
        #expect(unknown == 0)

        let probe = RowOpProbeStorage(base: storage)
        let empty = try await probe.transaction { txn in
            try await FedOutboxStore.deleteEntries(
                tableName: "items", rowKeys: [], in: txn, table: FederationSyncEngine.outboxTable)
        }
        #expect(empty == 0)
        #expect(probe.log.calls.isEmpty, "an empty key list reaches no row operation: \(probe.log.calls)")

        #expect(try await pairs(storage, in: FederationSyncEngine.outboxTable) == ["items/\(k1.uuidString)"])
    }

    @Test("outbox: a row key stored in the lowercase spelling matches")
    func dropByKeyMatchesEitherSpelling() async throws {
        let storage = try await makeStorage()
        let k1 = UUID()
        try await queue(storage, tableName: "items", rowKey: k1.uuidString.lowercased())

        let dropped = try await storage.transaction { txn in
            try await FedOutboxStore.deleteEntries(
                tableName: "items", rowKeys: [k1], in: txn, table: FederationSyncEngine.outboxTable)
        }

        #expect(dropped == 1)
        #expect(try await pairs(storage, in: FederationSyncEngine.outboxTable).isEmpty)
    }

    @Test("outbox: more keys than one IN-list chunk are all dropped")
    func dropByKeyCoversMoreThanOneChunk() async throws {
        let storage = try await makeStorage()
        // 460 keys give 920 spellings, more than one 900-value chunk.
        // Seed the appended row shape directly: this gate exercises chunked deletion,
        // not append's fence checks or coalescing.
        let keys = (0..<460).map { _ in UUID() }
        try await storage.transaction { txn in
            for key in keys {
                let entry = makeEntry(tableName: "items", rowKey: key.uuidString)
                _ = try await txn.rowStore.insert(table: FederationSyncEngine.outboxTable, values: [
                    "id": .uuid(entry.id),
                    "table_name": .text(entry.tableName),
                    "row_key": .text(entry.rowKey),
                    "hlc_wire": .blob(entry.hlcWireBytes),
                    "payload": .blob(entry.payload),
                    "enqueued_at": .text(entry.enqueuedAt),
                ])
            }
        }

        let dropped = try await storage.transaction { txn in
            try await FedOutboxStore.deleteEntries(
                tableName: "items", rowKeys: keys, in: txn, table: FederationSyncEngine.outboxTable)
        }

        #expect(dropped == 460)
        #expect(try await FedOutboxStore.count(from: storage, table: FederationSyncEngine.outboxTable) == 0)
    }

    @Test("outbox: a storage error reaches the caller unchanged")
    func dropByKeyStorageErrorPropagates() async throws {
        let storage = try await makeStorage()
        let k1 = UUID()
        try await queue(storage, tableName: "items", rowKey: k1.uuidString)
        let probe = RowOpProbeStorage(
            base: storage, refusing: [.init(table: FederationSyncEngine.outboxTable, op: .deleteSync)])

        do {
            _ = try await probe.transaction { txn in
                try await FedOutboxStore.deleteEntries(
                    tableName: "items", rowKeys: [k1], in: txn, table: FederationSyncEngine.outboxTable)
            }
            Issue.record("deleteEntries was expected to throw the probe's refusal")
        } catch let error as StorageError {
            #expect(isProbeInvalidQuery(error), "expected the probe's invalidQuery refusal, got \(error)")
        }
        #expect(try await pairs(storage, in: FederationSyncEngine.outboxTable) == ["items/\(k1.uuidString)"])
    }
}
