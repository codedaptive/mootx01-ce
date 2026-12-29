// FederationStateActor+FedSyncHLCWrite.swift
//
// Writes of the row-grain sync and tombstone HLCs in `_fed_sync_meta`.

import Foundation
import PersistenceKit
import SubstrateTypes

extension FederationStateActor {
    /// Persist a live-row sync HLC (`is_deleted = 0`) in `_fed_sync_meta`,
    /// inside the transaction so it commits with the row write it describes.
    func writeFedSyncHLC(
        storage transaction: any StorageTransaction, table: String, primaryKey: UUID,
        hlc: HLC, schemaVersion: Int, kitID: String
    ) async throws {
        try await writeFedSyncHLC(rowStore: transaction.rowStore, table: table, primaryKey: primaryKey,
                                   hlc: hlc, schemaVersion: schemaVersion, kitID: kitID)
    }

    /// Body of the transactional overload.
    private func writeFedSyncHLC(
        rowStore: any RowStore, table: String, primaryKey: UUID,
        hlc: HLC, schemaVersion: Int, kitID: String
    ) async throws {
        _ = try await rowStore.upsertSync(
            table: Self.fedSyncMetaTable,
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

    /// Persist a tombstone HLC (`is_deleted = 1`) in `_fed_sync_meta` after a
    /// hard-delete, inside the transaction so it commits with the hard-delete.
    /// An unconditional upsert: the LWW delete arm passes the larger of its
    /// HLC and the stored tombstone HLC, while `recordOutbound` and the
    /// fieldLevelLWW arm write their HLC as given.
    func writeFedTombstoneHLC(
        storage transaction: any StorageTransaction, table: String, primaryKey: UUID,
        hlc: HLC, schemaVersion: Int, kitID: String
    ) async throws {
        try await writeFedTombstoneHLC(rowStore: transaction.rowStore, table: table, primaryKey: primaryKey,
                                        hlc: hlc, schemaVersion: schemaVersion, kitID: kitID)
    }

    /// Body of the transactional overload.
    private func writeFedTombstoneHLC(
        rowStore: any RowStore, table: String, primaryKey: UUID,
        hlc: HLC, schemaVersion: Int, kitID: String
    ) async throws {
        _ = try await rowStore.upsertSync(
            table: Self.fedSyncMetaTable,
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
