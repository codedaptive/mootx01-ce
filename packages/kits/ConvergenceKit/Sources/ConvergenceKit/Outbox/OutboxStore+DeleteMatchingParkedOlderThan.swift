// OutboxStore+DeleteMatchingParkedOlderThan.swift
//
// The HLC-bounded overload of OutboxStore.deleteMatchingParked. The unbounded
// purge, deleteMatchingParked(tableName:rowKey:from:), is in
// OutboxStore+DeleteMatchingParked.swift.

import Foundation
import PersistenceKit
import SubstrateTypes

extension OutboxStore {

    /// `deleteMatchingParked(tableName:rowKey:from:)` bounded by `hlc`: removes
    /// only the row's parked entries whose HLC is strictly older than `hlc`.
    ///
    /// An LWW delete applied below the row's stored tombstone stamp must not
    /// drop a parked local write newer than that delete, so entries with an
    /// equal or newer HLC, or an HLC that does not decode, are kept.
    ///
    /// Query errors propagate; a failed per-entry delete is skipped. Each
    /// delete uses `deleteSync` so the purge emits no outbox entry (I-10).
    ///
    /// - Returns: Number of matched parked entries older than `hlc` whose
    ///   deletion was attempted, including failed deletions.
    @discardableResult
    package static func deleteMatchingParked(
        tableName: String,
        rowKey: String,
        olderThan hlc: HLC,
        from storage: any Storage
    ) async throws -> Int {
        let parked = try await storage.rowStore.query(
            table: table,
            where: .and([
                .eq(Column(table: table, name: "table_name"), .text(tableName)),
                .eq(Column(table: table, name: "row_key"),    .text(rowKey)),
                .eq(Column(table: table, name: "is_parked"),  .int(1)),
            ])
        )
        var purgedCount = 0
        for row in parked {
            guard case .uuid(let entryID) = row["id"],
                  case .blob(let wire) = row["hlc_wire"],
                  let entryHLC = try? HLC(wireBytes: [UInt8](wire)),
                  entryHLC < hlc else { continue }
            _ = try? await storage.rowStore.deleteSync(
                table: table,
                where: .eq(Column(table: table, name: "id"), .uuid(entryID))
            )
            purgedCount += 1
        }
        return purgedCount
    }
}
