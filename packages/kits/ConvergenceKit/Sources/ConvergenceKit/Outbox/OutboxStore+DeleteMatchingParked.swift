// OutboxStore+DeleteMatchingParked.swift
//
// The unbounded parked-entry purge after a tombstone wins. The HLC-bounded
// overload is in OutboxStore+DeleteMatchingParkedOlderThan.swift.

import Foundation
import PersistenceKit
import SubstrateTypes

extension OutboxStore {

    // MARK: - Tombstone purge

    /// Purge parked outbox entries for a (tableName, rowKey) after a tombstone wins.
    ///
    /// WHY only parked entries are removed:
    /// Parked entries (is_parked = 1) have permanently failed transport delivery
    /// and will never be pushed. Once a remote tombstone wins the LWW gate and
    /// hard-deletes the local row, these parked payloads can never be reconciled,
    /// so keeping them only wastes storage.
    ///
    /// Active entries are outside this parked-payload cleanup. Under row-level
    /// LWW, a newer local row HLC rejects the tombstone before this call;
    /// `remoteWins` instead applies the tombstone without that gate. This helper
    /// does not compare clocks or remove active entries under either policy.
    ///
    /// An OLDER active entry is a different matter: the inbound write beat it
    /// on the clock, so pushing it afterwards would put a stale value (or a
    /// stale resurrection of a deleted row) into the cloud. `deleteMatchingOlderThan`
    /// removes those; CloudKit's winning tombstone arms call both helpers.
    ///
    /// Uses `deleteSync` so the purge does not produce a new outbox entry (I-10).
    ///
    /// - Parameters:
    ///   - tableName: Application table of the deleted row.
    ///   - rowKey: UUID string of the deleted row (matches the TEXT column format).
    ///   - storage: The local PersistenceKit storage.
    /// - Returns: Number of matched parked entries with a decodable UUID whose
    ///   deletion was attempted, including failed deletions.
    @discardableResult
    public static func deleteMatchingParked(
        tableName: String,
        rowKey: String,
        from storage: any Storage
    ) async throws -> Int {
        // Query parked entries for (table_name, row_key) first; delete by id so
        // we touch only the targeted rows and avoid a broad DELETE without a PK gate.
        let parked = try await storage.rowStore.query(
            table: table,
            where: .and([
                .eq(Column(table: table, name: "table_name"), .text(tableName)),
                .eq(Column(table: table, name: "row_key"),    .text(rowKey)),
                .eq(Column(table: table, name: "is_parked"),  .int(1)),
            ])
        )
        guard !parked.isEmpty else { return 0 }

        var purgedCount = 0
        for row in parked {
            guard case .uuid(let entryID) = row["id"] else { continue }
            // deleteSync so this internal purge does not emit a new outbox entry (I-10).
            _ = try? await storage.rowStore.deleteSync(
                table: table,
                where: .eq(Column(table: table, name: "id"), .uuid(entryID))
            )
            purgedCount += 1
        }
        return purgedCount
    }
}
