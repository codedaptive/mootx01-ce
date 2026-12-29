// FedOutboxStore+Read.swift
//
// FedOutboxStore's read side: readBatch, count, and the row decoder readBatch uses.

import Foundation
import PersistenceKit
import SubstrateTypes

extension FedOutboxStore {

    // MARK: - Read batch

    /// Read all pending outbox entries, ordered by HLC ascending (oldest
    /// first for chronological delivery ordering).
    ///
    /// Does NOT delete the entries — they remain until the caller confirms
    /// them via `confirm(ids:from:table:)` after successful relay delivery.
    /// This is the read-without-consume pattern: if relay send fails, the
    /// entries stay for the next push cycle's retry.
    ///
    /// Ordering is done in Swift after decode, not with SQL `ORDER BY`.
    /// `hlc_wire` stores little-endian integers, so raw byte-lexicographic
    /// BLOB comparison (what SQLite's `ORDER BY` would do) does not preserve
    /// numeric order.
    public static func readBatch(
        from storage: any Storage,
        table: String
    ) async throws -> [FedOutboxEntry] {
        let rows = try await storage.rowStore.query(table: table, where: nil)
        let entries = rows.compactMap { decodeRow($0) }
        return entries.sorted { lhs, rhs in
            let lhsHLC = (try? HLC(wireBytes: [UInt8](lhs.hlcWireBytes))) ?? .zero
            let rhsHLC = (try? HLC(wireBytes: [UInt8](rhs.hlcWireBytes))) ?? .zero
            return lhsHLC < rhsHLC
        }
    }

    // MARK: - Count (for enable-time logging)

    /// Count pending outbox entries without decoding them. Delegates to
    /// RowStore.count(table:where:) for a SQL COUNT.
    public static func count(
        from storage: any Storage,
        table: String
    ) async throws -> Int {
        try await storage.rowStore.count(table: table, where: nil)
    }

    private static func decodeRow(_ row: StorageRow) -> FedOutboxEntry? {
        guard
            case .uuid(let id)         = row["id"],
            case .text(let tableName)  = row["table_name"],
            case .text(let rowKey)     = row["row_key"],
            case .blob(let hlcWire)    = row["hlc_wire"],
            case .blob(let payload)    = row["payload"],
            case .text(let enqueuedAt) = row["enqueued_at"]
        else { return nil }

        return FedOutboxEntry(
            id: id,
            tableName: tableName,
            rowKey: rowKey,
            hlcWireBytes: hlcWire,
            payload: payload,
            enqueuedAt: enqueuedAt
        )
    }
}
