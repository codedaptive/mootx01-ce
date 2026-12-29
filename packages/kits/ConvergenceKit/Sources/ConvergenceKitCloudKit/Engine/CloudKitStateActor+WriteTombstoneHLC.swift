// CloudKitStateActor+WriteTombstoneHLC.swift
//
// `writeTombstoneHLC`: the `storage:` and transaction overloads and the
// row-store implementation they share, writing a delete's stamp to `_ck_sync_meta`.

import Foundation
import ConvergenceKit
import PersistenceKit
import SubstrateTypes

extension CloudKitStateActor {

    /// Persist the delete HLC in `_ck_sync_meta` after a hard-delete.
    ///
    /// WHY the tombstone HLC must persist after the row is gone:
    /// a stale insert or upsert for the same (table, rowKey) arriving
    /// after the delete would find `localHLC = nil` if the side table entry
    /// were removed, accept the write, and resurrect the deleted row.
    /// Keeping the tombstone HLC blocks stale resurrections via the standard
    /// LWW gate. A newer insert (higher HLC) is still allowed — the gate
    /// only blocks HLCs strictly older than the tombstone (intentional
    /// recreate). The entry is eligible for GC after
    /// `SyncTombstone.gcRetentionSeconds`.
    func writeTombstoneHLC(
        storage: any Storage, table: String, primaryKey: UUID,
        hlc: HLC, schemaVersion: Int, kitID: String
    ) async throws {
        try await writeTombstoneHLC(rowStore: storage.rowStore, table: table, primaryKey: primaryKey,
                                     hlc: hlc, schemaVersion: schemaVersion, kitID: kitID)
    }

    /// Transactional variant of `writeTombstoneHLC(storage:table:primaryKey:hlc:schemaVersion:kitID:)`.
    ///
    /// `applyLWWInboundDelete` and `ApplyInbound`'s `.fieldLevelLWW` tombstone arm call
    /// this overload inside an open `storage.transaction { txn in ... }` block, so the
    /// hard-delete and the tombstone HLC commit together. Otherwise a crash between
    /// them could leave a deleted row with no tombstone HLC, and a later stale insert
    /// could resurrect it.
    func writeTombstoneHLC(
        storage transaction: any StorageTransaction, table: String, primaryKey: UUID,
        hlc: HLC, schemaVersion: Int, kitID: String
    ) async throws {
        try await writeTombstoneHLC(rowStore: transaction.rowStore, table: table, primaryKey: primaryKey,
                                     hlc: hlc, schemaVersion: schemaVersion, kitID: kitID)
    }

    /// Shared implementation — both overloads above only ever touch `.rowStore`.
    private func writeTombstoneHLC(
        rowStore: any RowStore, table: String, primaryKey: UUID,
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
                "is_deleted": .int(1)
            ],
            conflictColumns: ["table_name", "primary_key"]
        )
    }
}
