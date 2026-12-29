// OutboxStore+DeleteMatchingOlderThan.swift
//
// The purge of outbox entries an inbound write has beaten: the storage
// overload and the row-store overload an apply runs in its transaction.

import Foundation
import PersistenceKit
import SubstrateTypes

extension OutboxStore {

    // MARK: - Purge entries an inbound write has beaten

    /// Remove every outbox entry for `(tableName, rowKey)` whose HLC is older
    /// than `hlc`, parked or not.
    ///
    /// Once an inbound write wins its conflict policy, this clock filter drops
    /// superseded writes the device was still about to send. An entry older than
    /// the write that just came down has lost. Pushing it would hand CloudKit a stale
    /// value, and because push is a changed-keys save with no clock check, the
    /// cloud would take it, including a stale live write reviving a record that
    /// a newer tombstone had deleted. Entries with an equal or newer HLC are
    /// kept. The caller's conflict policy determines whether the inbound write
    /// applies; this helper only filters the queued entries by clock.
    /// Rows without a UUID id or a decodable full-width HLC are skipped.
    ///
    /// Uses `deleteSync` so the purge does not produce a new outbox entry (I-10).
    /// Every query or delete error propagates unchanged. No transaction is opened
    /// here; without a caller's transaction, earlier deletes can remain committed
    /// if a later delete fails. CloudKit's apply uses the package row-store overload
    /// with its transaction so the purge and the apply roll back together.
    ///
    /// - Parameters:
    ///   - tableName: Application table of the row the inbound write touched.
    ///   - rowKey: UUID string of that row (matches the TEXT column format).
    ///   - hlc: The inbound write's clock; entries strictly older are removed.
    ///   - storage: The local PersistenceKit storage.
    /// - Returns: The sum of the actual row counts returned by the deletes.
    @discardableResult
    public static func deleteMatchingOlderThan(
        tableName: String,
        rowKey: String,
        hlc: HLC,
        from storage: any Storage
    ) async throws -> Int {
        try await deleteMatchingOlderThan(
            tableName: tableName, rowKey: rowKey, hlc: hlc, in: storage.rowStore)
    }

    /// Uses the supplied row store so an apply can include the purge in its own
    /// transaction. Opens no transaction and propagates every storage error.
    @discardableResult
    package static func deleteMatchingOlderThan(
        tableName: String,
        rowKey: String,
        hlc: HLC,
        in rowStore: any RowStore
    ) async throws -> Int {
        let rows = try await rowStore.query(
            table: table,
            where: .and([
                .eq(Column(table: table, name: "table_name"), .text(tableName)),
                .eq(Column(table: table, name: "row_key"),    .text(rowKey)),
            ])
        )
        var purgedCount = 0
        for row in rows {
            guard case .uuid(let entryID) = row["id"],
                  case .blob(let wire) = row["hlc_wire"],
                  let entryHLC = try? HLC(wireBytes: [UInt8](wire)),
                  entryHLC < hlc
            else { continue }
            purgedCount += try await rowStore.deleteSync(
                table: table,
                where: .eq(Column(table: table, name: "id"), .uuid(entryID))
            )
        }
        return purgedCount
    }
}
