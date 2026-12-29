// FederationStateActor+FedSyncHLCRead.swift
//
// Reads of the row-grain sync and tombstone HLCs in `_fed_sync_meta`.

import Foundation
import ConvergenceKit
import PersistenceKit
import SubstrateTypes

extension FederationStateActor {
    /// The row-grain tombstone HLC, only while the row is tombstoned
    /// (`is_deleted == 1`); `nil` for no entry or a live row.
    ///
    /// The fieldLevelLWW apply needs it because a winning tombstone clears
    /// every column HLC, so a stale pre-delete edit would look like a first
    /// write and resurrect the row. The row-grain tombstone HLC survives the
    /// delete for this purpose.
    ///
    /// Gating the column merge on the unconditional row HLC
    /// (`readFedSyncHLC`) would instead reject a concurrent edit to a different
    /// column, defeating per-column resolution.
    ///
    /// The lastWriterWinsByHLC delete arm uses it too: a stored tombstone
    /// stamp does not make an incoming delete stale, and the arm writes the
    /// larger of the two tombstone HLCs.
    ///
    /// A read error is rethrown as `SyncError.transportFailure`
    /// (`InboundApplyRead`), so skew replay keeps the held record queued.
    func readFedTombstoneHLC(
        storage: any Storage, table: String, primaryKey: UUID
    ) async throws -> HLC? {
        try await readFedTombstoneHLC(rowStore: storage.rowStore, table: table, primaryKey: primaryKey)
    }

    /// Row-store overload, so the read can run inside a transaction.
    func readFedTombstoneHLC(
        rowStore: any RowStore, table: String, primaryKey: UUID
    ) async throws -> HLC? {
        let rows = try await InboundApplyRead.run(table: Self.fedSyncMetaTable) {
            try await rowStore.query(
                table: Self.fedSyncMetaTable,
                where: .and([
                    .eq(Column(table: Self.fedSyncMetaTable, name: "table_name"), .text(table)),
                    .eq(Column(table: Self.fedSyncMetaTable, name: "primary_key"), .text(primaryKey.uuidString))
                ])
            )
        }
        guard let row = rows.first,
              case .int(let isDeleted) = row["is_deleted"], isDeleted == 1,
              case .blob(let wire) = row["sync_hlc_wire"],
              let hlc = try? HLC(wireBytes: [UInt8](wire)) else { return nil }
        return hlc
    }

    /// Read the persisted sync HLC from `_fed_sync_meta` for a given row.
    /// Returns the HLC regardless of `is_deleted`, so in the LWW upsert gates
    /// a tombstone HLC rejects a stale write exactly as a live-row HLC does.
    /// The LWW delete arm pairs it with `readFedTombstoneHLC`: there only a
    /// live-row HLC makes a delete stale. A read error is rethrown
    /// as `SyncError.transportFailure` (`InboundApplyRead`), so skew replay
    /// keeps the held record queued.
    func readFedSyncHLC(
        storage: any Storage, table: String, primaryKey: UUID
    ) async throws -> HLC? {
        let rows = try await InboundApplyRead.run(table: Self.fedSyncMetaTable) {
            try await storage.rowStore.query(
                table: Self.fedSyncMetaTable,
                where: .and([
                    .eq(Column(table: Self.fedSyncMetaTable, name: "table_name"), .text(table)),
                    .eq(Column(table: Self.fedSyncMetaTable, name: "primary_key"), .text(primaryKey.uuidString))
                ])
            )
        }
        guard let row = rows.first,
              case .blob(let wire) = row["sync_hlc_wire"],
              let hlc = try? HLC(wireBytes: [UInt8](wire)) else { return nil }
        return hlc
    }
}
