// CloudKitStateActor+WriteSyncHLC.swift
//
// `writeSyncHLC`: the `storage:` and transaction overloads and the row-store
// implementation they share, writing a live row's stamp to `_ck_sync_meta`.

import Foundation
import ConvergenceKit
import PersistenceKit
import SubstrateTypes

extension CloudKitStateActor {

    /// Persist the sync HLC for a specific row after a successful upsert.
    /// Sets `is_deleted = 0` (live row, not a tombstone).
    func writeSyncHLC(
        storage: any Storage, table: String, primaryKey: UUID, pkColumn: String,
        hlc: HLC, schemaVersion: Int, kitID: String
    ) async throws {
        try await writeSyncHLC(rowStore: storage.rowStore, table: table, primaryKey: primaryKey,
                                pkColumn: pkColumn, hlc: hlc, schemaVersion: schemaVersion, kitID: kitID)
    }

    /// Transactional variant of `writeSyncHLC(storage:table:primaryKey:pkColumn:hlc:schemaVersion:kitID:)`.
    ///
    /// `ApplyInbound`'s `.lastWriterWinsByHLC` and `.fieldLevelLWW` arms, and its
    /// `.appendOnly` insert on tables with tombstones, call this overload inside an
    /// open `storage.transaction { txn in ... }` block, so the row-grain HLC write
    /// commits with the application-row value write. Split
    /// across two awaits, a crash between them could leave a committed value with a
    /// stale or missing `_ck_sync_meta` HLC, and a later stale edit would overwrite it.
    func writeSyncHLC(
        storage transaction: any StorageTransaction, table: String, primaryKey: UUID, pkColumn: String,
        hlc: HLC, schemaVersion: Int, kitID: String
    ) async throws {
        try await writeSyncHLC(rowStore: transaction.rowStore, table: table, primaryKey: primaryKey,
                                pkColumn: pkColumn, hlc: hlc, schemaVersion: schemaVersion, kitID: kitID)
    }

    /// Shared implementation — both overloads above only ever touch `.rowStore`.
    private func writeSyncHLC(
        rowStore: any RowStore, table: String, primaryKey: UUID, pkColumn: String,
        hlc: HLC, schemaVersion: Int, kitID: String
    ) async throws {
        _ = try await rowStore.upsertSync(
            table: Self.syncMetaTable,
            values: [
                "table_name": .text(table),
                "primary_key": .text(primaryKey.uuidString),
                "sync_hlc_wire": .blob(Data(hlc.wireBytes)),
                "schema_version": .int(Int64(schemaVersion)),
                "kit_id": .text(kitID),
                "is_deleted": .int(0)
            ],
            conflictColumns: ["table_name", "primary_key"]
        )
    }
}
