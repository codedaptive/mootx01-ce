// CloudKitStateActor+SyncMetaRow.swift
//
// `syncMetaRow`: the one-row `_ck_sync_meta` read behind the row-store
// `readSyncHLC` and `readTombstoneHLC`.

import Foundation
import ConvergenceKit
import PersistenceKit
import SubstrateTypes

extension CloudKitStateActor {

    /// The row's `_ck_sync_meta` entry, read through `InboundApplyRead`.
    func syncMetaRow(
        rowStore: any RowStore, table: String, primaryKey: UUID
    ) async throws -> StorageRow? {
        let syncMetaTable = CKSideSchema.syncMetaTable
        return try await InboundApplyRead.run(table: syncMetaTable) {
            try await rowStore.query(
                table: syncMetaTable,
                where: .and([
                    .eq(Column(table: syncMetaTable, name: "table_name"), .text(table)),
                    .eq(Column(table: syncMetaTable, name: "primary_key"), .text(primaryKey.uuidString))
                ])
            )
        }.first
    }
}
