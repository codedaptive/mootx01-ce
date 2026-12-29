// FedOutboxStore+Coalesce.swift
//
// FedOutboxStore's coalescing append on a row store, with the helpers only it
// uses. The coalescing rule is explained in the FedOutboxStore.swift header.

import ConvergenceKit
import Foundation
import PersistenceKit
import SubstrateTypes

extension FedOutboxStore {

    /// Coalescing runs only after the transactional overload has checked the fence.
    static func append(
        entry: FedOutboxEntry,
        to rowStore: any RowStore,
        table: String
    ) async throws {
        let existing = try await rowStore.query(
            table: table,
            where: .and([
                .eq(Column(table: table, name: "table_name"), .text(entry.tableName)),
                .eq(Column(table: table, name: "row_key"),    .text(entry.rowKey)),
            ])
        )

        if let existingRow = existing.first {
            guard
                case .blob(let existingWire) = existingRow["hlc_wire"],
                let existingHLC = try? HLC(wireBytes: [UInt8](existingWire))
            else {
                // Corrupt row — delete and replace.
                if case .uuid(let oldID) = existingRow["id"] {
                    _ = try await rowStore.delete(
                        table: table,
                        where: .eq(Column(table: table, name: "id"), .uuid(oldID))
                    )
                }
                try await insertEntry(entry, to: rowStore, table: table)
                return
            }
            guard let incomingHLC = try? HLC(wireBytes: [UInt8](entry.hlcWireBytes)) else {
                // Malformed incoming entry — should never happen (always minted
                // via HLC.wireBytes at capture time); fail loud rather than
                // silently coalescing against an undecodable value.
                assertionFailure("FedOutboxStore.append: entry.hlcWireBytes failed to decode")
                return
            }

            if existingHLC >= incomingHLC {
                return
            }

            let replacement = try coalescingColumnHLCs(from: existingRow, into: entry)
            if case .uuid(let oldID) = existingRow["id"] {
                _ = try await rowStore.delete(
                    table: table,
                    where: .eq(Column(table: table, name: "id"), .uuid(oldID))
                )
            }
            try await insertEntry(replacement, to: rowStore, table: table)
            return
        }

        try await insertEntry(entry, to: rowStore, table: table)
    }

    // MARK: - Internal helpers

    /// Preserve stamps from queued edits while keeping the incoming record's body.
    private static func coalescingColumnHLCs(
        from existingRow: StorageRow,
        into entry: FedOutboxEntry
    ) throws -> FedOutboxEntry {
        guard case .blob(let payload) = existingRow["payload"],
              let stale = try? JSONDecoder().decode(SyncRecord.self, from: payload),
              let incoming = try? JSONDecoder().decode(SyncRecord.self, from: entry.payload),
              let staleMap = stale.columnHLCs,
              let incomingMap = incoming.columnHLCs else { return entry }

        return FedOutboxEntry(
            id: entry.id, tableName: entry.tableName, rowKey: entry.rowKey,
            hlcWireBytes: entry.hlcWireBytes,
            payload: try JSONEncoder().encode(SyncRecord(
                table: incoming.table, event: incoming.event, rowKey: incoming.rowKey,
                values: incoming.values, hlc: incoming.hlc,
                schemaVersion: incoming.schemaVersion, kitID: incoming.kitID,
                syncDeleted: incoming.syncDeleted,
                columnHLCs: staleMap.merge(with: incomingMap))),
            enqueuedAt: entry.enqueuedAt
        )
    }

    /// Writes `hlc_wire` (full-width) directly from
    /// `entry.hlcWireBytes`. The legacy `packed_hlc` column is deliberately
    /// OMITTED from `values`: it is NOT NULL with a SQL DEFAULT of 0, so the
    /// backend fills it in without our having to write a now-meaningless
    /// value.
    private static func insertEntry(
        _ entry: FedOutboxEntry,
        to rowStore: any RowStore,
        table: String
    ) async throws {
        let values: [String: TypedValue] = [
            "id":          .uuid(entry.id),
            "table_name":  .text(entry.tableName),
            "row_key":     .text(entry.rowKey),
            "hlc_wire":    .blob(entry.hlcWireBytes),
            "payload":     .blob(entry.payload),
            "enqueued_at": .text(entry.enqueuedAt),
        ]
        // Use insert (not upsert) because coalescing above guarantees no
        // existing entry for this (table_name, row_key) by the time we arrive.
        _ = try await rowStore.insert(table: table, values: values)
    }
}
