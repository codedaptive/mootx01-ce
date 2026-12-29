// OutboxStore+Read.swift
//
// Reads of pending and parked outbox entries: readBatch, parkedEntries,
// drainLeftovers, and the row decoder they share.

import Foundation
import PersistenceKit
import SubstrateTypes

extension OutboxStore {

    // MARK: - Read batch

    /// Read up to `limit` pending outbox entries, ordered by HLC ascending
    /// (oldest first, so re-delivery after a failure preserves chronological order).
    ///
    /// **Parked entries are excluded.** Entries with `is_parked == 1` have
    /// permanently failed and are filtered out here; use `parkedEntries(from:)`
    /// for diagnostics access.
    ///
    /// Does NOT delete the entries — they remain in the outbox until the caller
    /// confirms them via `confirm(ids:from:)`. This is the read-without-consume
    /// pattern: the transport failure path is a no-op (entries stay intact).
    ///
    /// Ordering happens in Swift after decode, not via SQL `ORDER BY`. `hlc_wire`
    /// stores `HLC.wireBytes`, which begins with the little-endian `physicalTime`,
    /// so raw byte-wise BLOB comparison does not preserve numeric order.
    /// `HLC: Comparable` (SubstrateTypes) is the only correct ordering. The full
    /// candidate set is sorted in Swift, not just the SQL page. `enqueued_at`
    /// cannot stand in as a SQL sort key either: `remintAll` keeps the original
    /// `enqueuedAt` while it assigns a new HLC on re-enrollment, so the two
    /// decorrelate. The outbox is a bounded pending-delivery queue, not a
    /// historical log, so fetching the full set is cheap in the normal case.
    /// `limit` applies to the sorted result.
    public static func readBatch(from storage: any Storage, limit: Int = 256) async throws -> [OutboxEntry] {
        let rows = try await storage.rowStore.query(table: table, where: nil)
        // Filter parked entries in Swift. The is_parked column may be absent on
        // rows written before the v3 migration; decodeRow defaults it to false,
        // so pre-migration rows are treated as active (correct behaviour).
        let entries = rows.compactMap { decodeRow($0) }.filter { !$0.isParked }
        let sorted = entries.sorted { lhs, rhs in
            let lhsHLC = (try? HLC(wireBytes: [UInt8](lhs.hlcWireBytes))) ?? .zero
            let rhsHLC = (try? HLC(wireBytes: [UInt8](rhs.hlcWireBytes))) ?? .zero
            return lhsHLC < rhsHLC
        }
        return Array(sorted.prefix(limit))
    }

    // MARK: - Diagnostics: parked entries

    /// Read all parked outbox entries.
    ///
    /// Returns entries that have been marked `is_parked = 1` due to a permanent
    /// push failure (quota exceeded or record too large). These entries are
    /// excluded from normal push batches but remain in the table so the host app
    /// can surface a user-visible warning.
    ///
    /// Ordered by HLC ascending (oldest first). See `readBatch`'s doc comment for
    /// why ordering is done in Swift, not SQL `ORDER BY`.
    public static func parkedEntries(from storage: any Storage) async throws -> [OutboxEntry] {
        let rows = try await storage.rowStore.query(table: table, where: nil)
        let entries = rows.compactMap { decodeRow($0) }.filter { $0.isParked }
        return entries.sorted { lhs, rhs in
            let lhsHLC = (try? HLC(wireBytes: [UInt8](lhs.hlcWireBytes))) ?? .zero
            let rhsHLC = (try? HLC(wireBytes: [UInt8](rhs.hlcWireBytes))) ?? .zero
            return lhsHLC < rhsHLC
        }
    }

    // MARK: - Drain leftovers on enable

    /// Read all pending outbox entries that survived from a previous process
    /// lifetime. Called by `CloudKitStateActor.enable()` to discover unconfirmed
    /// changes so a push cycle can be scheduled immediately after enable.
    ///
    /// Returns only active (non-parked) entries; parked entries are skipped
    /// because they will not be pushed regardless.
    ///
    /// Semantically equivalent to `readBatch(limit: Int.max)`. The separate
    /// function name documents the enable-time intent and lets callers distinguish
    /// it from normal push-cycle batch reads.
    public static func drainLeftovers(from storage: any Storage) async throws -> [OutboxEntry] {
        try await readBatch(from: storage, limit: Int.max)
    }

    // MARK: - Private helpers

    private static func decodeRow(_ row: StorageRow) -> OutboxEntry? {
        guard
            case .uuid(let id)          = row["id"],
            case .text(let tableName)   = row["table_name"],
            case .text(let rowKey)      = row["row_key"],
            case .text(let eventRaw)    = row["event"],
            case .blob(let hlcWire)     = row["hlc_wire"],
            case .text(let enqueuedAt)  = row["enqueued_at"],
            let event = SyncEventKind(rawValue: eventRaw)
        else { return nil }

        // values is nullable; absent or .null both map to nil.
        let valuesData: Data?
        switch row["values"] {
        case .blob(let d): valuesData = d
        default:           valuesData = nil
        }

        // retry_count and is_parked may be absent on rows written before the v3
        // migration. Default both to 0/false so pre-migration rows behave as active.
        let retryCount: Int
        if case .int(let c) = row["retry_count"] { retryCount = Int(c) } else { retryCount = 0 }

        let isParked: Bool
        if case .int(let p) = row["is_parked"] { isParked = p != 0 } else { isParked = false }

        // column_hlcs is nullable; absent on rows written before v6 migration.
        let columnHLCsData: Data?
        switch row["column_hlcs"] {
        case .blob(let d): columnHLCsData = d
        default:           columnHLCsData = nil
        }

        return OutboxEntry(
            id: id,
            tableName: tableName,
            rowKey: rowKey,
            event: event,
            valuesData: valuesData,
            hlcWireBytes: hlcWire,
            enqueuedAt: enqueuedAt,
            retryCount: retryCount,
            isParked: isParked,
            columnHLCsData: columnHLCsData
        )
    }
}
