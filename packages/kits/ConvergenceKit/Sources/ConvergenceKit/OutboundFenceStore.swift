// OutboundFenceStore.swift

import Foundation
import PersistenceKit

/// Durable outbound fences, owned separately by each backend's side declaration.
/// Fences are kept forever: an earlier committed notification may still be delivered.
public enum OutboundFenceStore {
    /// Fence the logical UUID keys in the caller's transaction, returning the number
    /// newly fenced. Writes use lowercase UUID text; either stored spelling matches.
    /// Duplicate keys are ignored and an empty list touches no storage.
    ///
    /// The caller must ensure the declaration owning `sideTable` on the same storage
    /// instance first. This call neither ensures nor probes a schema, drops outbox
    /// entries, nor catches storage errors. Its sync-tagged writes commit or roll back
    /// with the caller's transaction. Each statement binds at most 900 values total,
    /// including the application table name.
    @discardableResult
    public static func fenceEntries(
        tableName: String,
        rowKeys: [UUID],
        in transaction: any StorageTransaction,
        sideTable: String
    ) async throws -> Int {
        let keys = Set(rowKeys).map { $0.uuidString.lowercased() }.sorted()
        guard !keys.isEmpty else { return 0 }
        // Each key needs at most two spellings, plus one binding for table_name.
        // InList's full 900-key chunk would exceed the fence's total-binding limit.
        let keysPerChunk = (InList.chunkSize - 1) / 2
        var inserted = 0
        for start in stride(from: 0, to: keys.count, by: keysPerChunk) {
            let chunk = keys[start..<min(start + keysPerChunk, keys.count)]
            let rows = try await transaction.rowStore.query(
                table: sideTable,
                where: .and([
                    .eq(Column(table: sideTable, name: "table_name"), .text(tableName)),
                    .in(Column(table: sideTable, name: "row_key"),
                        chunk.flatMap { [.text($0), .text($0.uppercased())] }),
                ])
            )
            let existing = Set(rows.compactMap { row -> String? in
                guard case .text(let key) = row["row_key"] else { return nil }
                return key.lowercased()
            })
            for key in chunk where !existing.contains(key) {
                _ = try await transaction.rowStore.insertSync(table: sideTable, values: [
                    "table_name": .text(tableName),
                    "row_key": .text(key),
                ])
                inserted += 1
            }
        }
        return inserted
    }

    /// Read through the append transaction, or freshly at the transport boundary.
    /// Storage errors are decisions that failed, never evidence of an absent fence.
    package static func contains(
        tableName: String, rowKey: String, in rowStore: any RowStore, sideTable: String
    ) async throws -> Bool {
        let rows = try await rowStore.query(
            table: sideTable,
            where: .and([
                .eq(Column(table: sideTable, name: "table_name"), .text(tableName)),
                .in(Column(table: sideTable, name: "row_key"),
                    Set([rowKey.lowercased(), rowKey.uppercased()]).sorted().map { .text($0) }),
            ]),
            orderBy: [], limit: 1, offset: nil
        )
        return !rows.isEmpty
    }

    /// Remove fenced snapshot entries independently of delivery confirmation or retry.
    /// No transaction is held across a transport handoff: a check before an expunge's
    /// commit permits that send, and a handed-off batch cannot be recalled.
    package static func removeFencedEntries(
        _ entries: [(id: UUID, tableName: String, rowKey: String)],
        from storage: any Storage,
        sideTable: String,
        outboxTable: String
    ) async throws -> Set<UUID> {
        var removed = Set<UUID>()
        do {
            for entry in entries {
                guard try await contains(tableName: entry.tableName, rowKey: entry.rowKey,
                                         in: storage.rowStore, sideTable: sideTable) else { continue }
                _ = try await storage.rowStore.deleteSync(
                    table: outboxTable,
                    where: .eq(Column(table: outboxTable, name: "id"), .uuid(entry.id))
                )
                removed.insert(entry.id)
            }
        } catch {
            throw SyncError.transportFailure(detail: "outbound fence check or purge: \(error)")
        }
        return removed
    }
}
