// ExpungeFenceTests+FenceWrite.swift: expunge fence tests of the fence write contract.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

extension FederationExpungeFenceTests {

    // MARK: Fence write contract

    @Test func expunge_fence_empty_keys_touch_no_storage() async throws {
        let storage = try await makeStorage()
        let probe = RowOpProbeStorage(base: storage)
        let fenced = try await probe.transaction(isolation: .serializable) { txn in
            try await OutboundFenceStore.fenceEntries(tableName: "items", rowKeys: [], in: txn, sideTable: fenceTable)
        }
        #expect(fenced == 0)
        #expect(probe.log.calls.isEmpty, "an empty key list reaches no row operation: \(probe.log.calls)")
        #expect(try await fencedKeys(storage).isEmpty)
    }

    @Test func expunge_fence_matches_either_uuid_spelling() async throws {
        let storage = try await makeStorage()
        let k1 = UUID(), k2 = UUID(), k3 = UUID()
        #expect(try await fence(storage, keys: [k1]) == 1)
        #expect(try await fence(storage, keys: [k1]) == 0, "a key already fenced is not newly fenced")
        // A row already stored in the uppercase spelling (Swift's form) counts as fenced.
        _ = try await storage.rowStore.insertSync(table: fenceTable, values: [
            "table_name": .text("items"),
            "row_key": .text(k2.uuidString),
        ])
        #expect(try await fence(storage, keys: [k2]) == 0)
        #expect(try await fence(storage, keys: [k3, k3]) == 1, "a duplicate logical key is counted once")

        for key in [k1, k2, k3] {
            for spelling in [key.uuidString, key.uuidString.lowercased()] {
                try await appendEntry(
                    try queuedEntry(key: key, spelling: spelling), to: storage, viaTransaction: false)
            }
        }
        #expect(try await queuedKeys(storage).isEmpty, "both spellings of a fenced key are refused")
    }

    @Test func expunge_fence_more_than_900_keys_are_chunked() async throws {
        let base = try await makeStorage()
        let storage = RowOpProbeStorage(base: base)
        // 449 UUID keys fit per statement (two spellings plus table_name); 450 needs two.
        let keys = (0..<450).map { _ in UUID() }
        #expect(try await fence(storage, keys: keys) == 450)
        let statements = storage.log.observations.filter { $0.call.table == fenceTable }
        let reads = statements.filter { $0.call.op == .query || $0.call.op == .count }
        #expect(reads.count > 1, "this input must cross a statement boundary")
        #expect(statements.filter { $0.call.op == .insertSync }.count == 450)
        for statement in statements {
            #expect(statement.bindings.contains(.text("items")), "table_name is included in the bound total")
            #expect(statement.bindings.count <= 900, "fence statements bind at most 900 TOTAL, not 901")
        }
        for read in reads {
            #expect(read.bindings.count - 1 <= 899, "one binding is reserved for table_name")
        }
        #expect(try await storage.rowStore.count(table: fenceTable, where: nil) == 450)
        #expect(try await fence(storage, keys: keys) == 0, "a second pass finds every key already fenced")
        try await appendEntry(try queuedEntry(key: keys[449]), to: storage, viaTransaction: false)
        #expect(try await queuedKeys(storage).isEmpty, "a key from the last chunk is refused")
    }

    @Test func expunge_fence_rollback_restores_fence_and_outbox() async throws {
        let storage = try await makeStorage()
        let key = UUID()
        let original = try queuedEntry(key: key, note: "original")
        try await original.appendTo(storage)
        do {
            try await storage.transaction(isolation: .serializable) { txn in
                _ = try await OutboundFenceStore.fenceEntries(
                    tableName: "items", rowKeys: [key], in: txn, sideTable: fenceTable)
                _ = try await FedOutboxStore.deleteEntries(
                    tableName: "items", rowKeys: [key], in: txn, table: outboxTable)
                throw ExpungeFenceRollback()
            }
            Issue.record("the transaction was expected to roll back")
        } catch is ExpungeFenceRollback {}

        #expect(try await fencedKeys(storage).isEmpty, "the fence rolls back with its transaction")
        #expect(try await FedOutboxStore.readBatch(from: storage, table: outboxTable).map(\.payload)
                == [original.payload], "the dropped entry is restored")
        // The key is not fenced: a newer write replaces the restored entry.
        let newer = try queuedEntry(key: key, time: 2_000, note: "newer")
        try await newer.appendTo(storage)
        #expect(try await FedOutboxStore.readBatch(from: storage, table: outboxTable).map(\.payload)
                == [newer.payload])
    }
}
