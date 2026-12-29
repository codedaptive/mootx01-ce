// OutboxStore+Coalescing.swift
//
// The row-store overload of OutboxStore.append, which applies the coalescing
// rule (see the OutboxStore.swift header), and the insert it ends in. The
// storage and transaction overloads are in OutboxStore.swift.

import Foundation
import PersistenceKit
import SubstrateTypes

extension OutboxStore {

    /// Coalescing runs only after transactional append or re-mint has checked the fence.
    package static func append(entry: OutboxEntry, to rowStore: any RowStore) async throws {
        // Check for an existing entry for the same (table, row_key).
        let existing = try await rowStore.query(
            table: table,
            where: .and([
                .eq(Column(table: table, name: "table_name"), .text(entry.tableName)),
                .eq(Column(table: table, name: "row_key"),    .text(entry.rowKey)),
            ])
        )

        if let existingRow = existing.first {
            // Extract the stored full-width wire HLC.
            guard case .blob(let existingWire) = existingRow["hlc_wire"],
                  let existingHLC = try? HLC(wireBytes: [UInt8](existingWire)) else {
                // Corrupt row; delete and replace.
                if case .uuid(let oldID) = existingRow["id"] {
                    _ = try await rowStore.delete(
                        table: table,
                        where: .eq(Column(table: table, name: "id"), .uuid(oldID))
                    )
                }
                try await insertEntry(entry, to: rowStore)
                return
            }
            guard let incomingHLC = try? HLC(wireBytes: [UInt8](entry.hlcWireBytes)) else {
                // Malformed incoming entry — should never happen (always minted
                // via HLC.wireBytes at capture time); fail loud rather than
                // silently coalescing against an undecodable value.
                assertionFailure("OutboxStore.append: entry.hlcWireBytes failed to decode")
                return
            }

            // Newest-wins: if the stored entry is already newer (or equal), skip.
            if existingHLC >= incomingHLC {
                return
            }

            // Incoming is newer: delete the stale entry and insert the new one.
            // For fieldLevelLWW entries, MERGE column HLC maps so that columns
            // present only in the stale entry are not silently discarded.
            //
            // WHY merge rather than replace:
            // The newer write may cover only some of the columns the stale entry
            // covers. Replacing the column HLCs would drop the per-column records
            // of columns not yet pushed. The receiver would then see an incomplete
            // map and skip missing columns that already have a local HLC. Merging
            // keeps the highest available HLC per column so those changes can be
            // compared at the receiver.
            var entryToInsert = entry
            if let existingID = existingRow["id"], case .uuid(let oldID) = existingID {
                // Decode the stale entry's column HLCs, if any.
                let staleColumnHLCsData: Data?
                switch existingRow["column_hlcs"] {
                case .blob(let d): staleColumnHLCsData = d
                default:           staleColumnHLCsData = nil
                }

                if let staleData = staleColumnHLCsData,
                   let incomingData = entry.columnHLCsData,
                   let staleMap = try? JSONDecoder().decode(ColumnHLCMap.self, from: staleData),
                   let incomingMap = try? JSONDecoder().decode(ColumnHLCMap.self, from: incomingData) {
                    // Both entries have column HLC data — merge keeping newest per column.
                    let merged = staleMap.merge(with: incomingMap)
                    if let mergedData = try? JSONEncoder().encode(merged) {
                        entryToInsert = OutboxEntry(
                            id: entry.id,
                            tableName: entry.tableName,
                            rowKey: entry.rowKey,
                            event: entry.event,
                            valuesData: entry.valuesData,
                            hlcWireBytes: entry.hlcWireBytes,
                            enqueuedAt: entry.enqueuedAt,
                            retryCount: entry.retryCount,
                            isParked: entry.isParked,
                            columnHLCsData: mergedData
                        )
                    }
                }
                // No merge needed if only one side has column HLC data (or neither does);
                // the incoming entry's columnHLCsData is used as-is.

                _ = try await rowStore.delete(
                    table: table,
                    where: .eq(Column(table: table, name: "id"), .uuid(oldID))
                )
            }

            try await insertEntry(entryToInsert, to: rowStore)
            return
        }

        // No existing entry for (tableName, rowKey) — insert fresh.
        try await insertEntry(entry, to: rowStore)
    }

    // MARK: - Private helpers

    /// Only transactional append and re-mint paths that passed the fence check reach this insert.
    ///
    /// Writes `hlc_wire` (full-width) from `entry.hlcWireBytes`. The legacy `hlc`
    /// column is omitted: it is NOT NULL with a SQL DEFAULT of 0, so the backend
    /// fills it in without a now-meaningless value being written.
    private static func insertEntry(_ entry: OutboxEntry, to rowStore: any RowStore) async throws {
        var values: [String: TypedValue] = [
            "id":           .uuid(entry.id),
            "table_name":   .text(entry.tableName),
            "row_key":      .text(entry.rowKey),
            "event":        .text(entry.event.rawValue),
            "hlc_wire":     .blob(entry.hlcWireBytes),
            "enqueued_at":  .text(entry.enqueuedAt),
            "retry_count":  .int(Int64(entry.retryCount)),
            "is_parked":    .int(entry.isParked ? 1 : 0),
        ]
        if let blob = entry.valuesData {
            values["values"] = .blob(blob)
        }
        // column_hlcs is nullable; only set when present (fieldLevelLWW entries).
        if let colBlob = entry.columnHLCsData {
            values["column_hlcs"] = .blob(colBlob)
        }
        // Use insert (not upsert) because coalescing already guarantees no
        // existing entry for this (table_name, row_key) by the time we reach
        // this point. The `id` UUID is fresh per entry.
        _ = try await rowStore.insert(table: table, values: values)
    }
}
