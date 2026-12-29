// ExpungeFenceStoreQueries.swift: the expunge fence tests' append, fence and erasure calls and side-table reads.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

/// Appends `entry` through the storage overload, or through the transaction overload in a block.
func appendEntry(_ entry: FedOutboxEntry, to storage: any Storage, viaTransaction: Bool) async throws {
    if viaTransaction {
        try await storage.transaction(isolation: .serializable) { txn in
            try await FedOutboxStore.append(entry: entry, to: txn, table: outboxTable)
        }
    } else {
        try await FedOutboxStore.append(entry: entry, to: storage, table: outboxTable)
    }
}

/// Fences `keys` of `table` in one transaction, and returns the number of newly fenced keys.
func fence(_ storage: any Storage, table: String = "items", keys: [UUID]) async throws -> Int {
    try await storage.transaction(isolation: .serializable) { txn in
        try await OutboundFenceStore.fenceEntries(tableName: table, rowKeys: keys, in: txn, sideTable: fenceTable)
    }
}

/// The erasure: fences `keys` and drops their queued entries, in one transaction.
func expunge(
    _ storage: any Storage, table: String = "items", keys: [UUID]
) async throws -> (fenced: Int, dropped: Int) {
    try await storage.transaction(isolation: .serializable) { txn in
        let fenced = try await OutboundFenceStore.fenceEntries(
            tableName: table, rowKeys: keys, in: txn, sideTable: fenceTable)
        let dropped = try await FedOutboxStore.deleteEntries(
            tableName: table, rowKeys: keys, in: txn, table: outboxTable)
        return (fenced: fenced, dropped: dropped)
    }
}

/// The row keys fenced for `table`.
func fencedKeys(_ storage: any Storage, table: String = "items") async throws -> Set<UUID> {
    let rows = try await storage.rowStore.query(table: fenceTable, where: nil)
    return Set(rows.compactMap { row -> UUID? in
        guard case .text(let name) = row["table_name"], name == table,
              case .text(let key) = row["row_key"] else { return nil }
        return UUID(uuidString: key)
    })
}

/// The row keys of every queued outbox entry.
func queuedKeys(_ storage: any Storage) async throws -> Set<UUID> {
    let entries = try await FedOutboxStore.readBatch(from: storage, table: outboxTable)
    return Set(entries.compactMap { UUID(uuidString: $0.rowKey) })
}

/// The number of rows in side table `table` whose `primary_key` is `key`.
func sideRows(_ storage: any Storage, table: String, key: UUID) async throws -> Int {
    let rows = try await storage.rowStore.query(table: table, where: nil)
    return rows.filter { row in
        guard case .text(let primaryKey) = row["primary_key"] else { return false }
        return UUID(uuidString: primaryKey) == key
    }.count
}
