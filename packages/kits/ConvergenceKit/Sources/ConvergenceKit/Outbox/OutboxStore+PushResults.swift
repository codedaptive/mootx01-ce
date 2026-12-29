// OutboxStore+PushResults.swift
//
// Per-record push results on outbox entries: confirm, park and
// incrementRetryCount.

import Foundation
import PersistenceKit
import SubstrateTypes

extension OutboxStore {

    // MARK: - Confirm (delete on transport success)

    /// Delete the outbox entries identified by `ids`, signalling that the
    /// transport has successfully delivered those records.
    ///
    /// Only the entries listed in `ids` are removed; any entries not in `ids`
    /// (e.g. entries appended after the batch was read) remain in the outbox
    /// for the next push cycle.
    public static func confirm(ids: [UUID], from storage: any Storage) async throws {
        guard !ids.isEmpty else { return }
        for id in ids {
            _ = try await storage.rowStore.delete(
                table: table,
                where: .eq(Column(table: table, name: "id"), .uuid(id))
            )
        }
    }

    // MARK: - Park (permanent failure)

    /// Mark the entry identified by `id` as permanently failed.
    ///
    /// Sets `is_parked = 1`. Parked entries are excluded from `readBatch` and
    /// will never be pushed again. They remain in the table and are visible via
    /// `parkedEntries(from:)` so the host app can surface a diagnostic warning
    /// (e.g. "some changes could not be synced because your iCloud storage is
    /// full").
    public static func park(id: UUID, from storage: any Storage) async throws {
        _ = try await storage.rowStore.update(
            table: table,
            values: ["is_parked": .int(1)],
            where: .eq(Column(table: table, name: "id"), .uuid(id))
        )
    }

    // MARK: - Increment retry count

    /// Increment the `retry_count` for the entry identified by `id`.
    ///
    /// Called after a retryable or conflict error so the host app can surface
    /// entries that are stuck in a retry loop. The count is informational —
    /// OutboxStore does not apply a retry cap; callers decide when to give up
    /// and park an entry.
    public static func incrementRetryCount(id: UUID, from storage: any Storage) async throws {
        // Read the current count, increment, write back.
        // This is a read-modify-write; safe here because the outbox is single-
        // writer (the CloudKitStateActor's serial push cycle).
        let rows = try await storage.rowStore.query(
            table: table,
            where: .eq(Column(table: table, name: "id"), .uuid(id))
        )
        guard let row = rows.first else { return }
        let current: Int
        if case .int(let c) = row["retry_count"] {
            current = Int(c)
        } else {
            current = 0
        }
        _ = try await storage.rowStore.update(
            table: table,
            values: ["retry_count": .int(Int64(current + 1))],
            where: .eq(Column(table: table, name: "id"), .uuid(id))
        )
    }
}
