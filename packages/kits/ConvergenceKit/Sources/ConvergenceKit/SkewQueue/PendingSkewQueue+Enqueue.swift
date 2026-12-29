// PendingSkewQueue+Enqueue.swift
//
// Enqueue into the pending-skew side table, and the cap enforcement that
// evicts the oldest entries when the table exceeds `cap`.

import Foundation
import PersistenceKit
import SubstrateTypes

extension PendingSkewQueue {

    // MARK: - Enqueue

    /// Enqueue a SyncRecord in the pending-skew side table.
    ///
    /// Upserts the entry under its derived `entryID(for:)` primary key, stamps
    /// `received_at` from the caller's `now`, then calls `evictIfNeeded` to keep
    /// the table at or below `cap`. Re-delivery refreshes the same held entry.
    ///
    /// - Parameters:
    ///   - record: The SyncRecord to hold. Typically a future-schema record
    ///             from the pull path (record.schemaVersion > manifest.schemaVersion).
    ///   - storage: The local PersistenceKit storage.
    ///   - sideTable: The table name to write to — `CKSideSchema.pendingSkewTable`
    ///                for CloudKit; `FederationSyncEngine.pendingSkewTable` for
    ///                Federation.
    ///   - now: The pull cycle's single clock sample, persisted as ISO8601 TEXT.
    public static func enqueue(
        _ record: SyncRecord,
        to storage: any Storage,
        sideTable: String,
        now: Date
    ) async throws {
        let payload = try JSONEncoder().encode(record)
        let id = entryID(for: record)
        let receivedAt = ISO8601DateFormatter().string(from: now)
        // upsertSync stamps origin: .syncApply so the storage observer does
        // not re-enter the outbox for this internal side-table write (I-10).
        _ = try await storage.rowStore.upsertSync(
            table: sideTable,
            values: [
                "id":             .uuid(id),
                "table_name":     .text(record.table),
                "row_key":        .text(record.rowKey.uuidString),
                "schema_version": .int(Int64(record.schemaVersion)),
                "received_at":    .text(receivedAt),
                "payload":        .blob(payload),
            ],
            conflictColumns: ["id"]
        )
        _ = try await evictIfNeeded(cap: cap, from: storage, sideTable: sideTable)
    }

    // MARK: - Cap enforcement

    /// Evict the oldest entries when the table exceeds `cap`.
    ///
    /// Oldest is defined by `received_at` ascending (ISO8601 sorts
    /// lexicographically, equivalent to chronological oldest-first), then `id`
    /// ascending so a shared cycle timestamp never makes eviction insertion-dependent.
    /// Uses `deleteSync` so eviction writes do not produce outbox entries.
    ///
    /// The caller is responsible for logging when eviction occurs; this
    /// function returns the count so the engine can log at the appropriate
    /// severity (warning-level, since an evicted record stays missing until the
    /// sender writes its row again).
    ///
    /// - Returns: Number of entries evicted. Zero when at or below cap.
    @discardableResult
    public static func evictIfNeeded(
        cap: Int,
        from storage: any Storage,
        sideTable: String
    ) async throws -> Int {
        let total = try await storage.rowStore.count(table: sideTable, where: nil)
        guard total > cap else { return 0 }
        let excess = total - cap
        // The id tie-break makes same-cycle eviction independent of insertion order.
        let oldest = try await storage.rowStore.query(
            table: sideTable,
            where: nil,
            orderBy: [
                OrderClause(column: Column(table: sideTable, name: "received_at"), direction: .ascending),
                OrderClause(column: Column(table: sideTable, name: "id"), direction: .ascending),
            ],
            limit: excess,
            offset: nil
        )
        let ids = oldest.compactMap { row -> TypedValue? in
            guard case .uuid(let id) = row["id"] else { return nil }
            return .uuid(id)
        }
        guard !ids.isEmpty else { return 0 }
        // deleteSync so eviction does not produce outbox entries (I-10).
        _ = try? await storage.rowStore.deleteSync(
            table: sideTable,
            where: .in(Column(table: sideTable, name: "id"), ids)
        )
        return ids.count
    }
}
