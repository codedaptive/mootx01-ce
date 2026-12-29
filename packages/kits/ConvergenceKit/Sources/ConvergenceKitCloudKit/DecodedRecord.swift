// DecodedRecord.swift
//
// A CKRecord decoded by CKRecordMapping.decode: table, row key,
// application values, sync metadata and tombstone flag.

import Foundation
import ConvergenceKit
import PersistenceKit
import SubstrateTypes

public struct DecodedRecord: Sendable {
    public let table: String
    public let rowKey: UUID
    /// App-data values. Contains no `moot_sync_*` keys.
    public let values: [String: TypedValue]
    /// Sync metadata extracted during decode.
    public let syncMeta: SyncMeta
    /// True when this record represents a delete tombstone (`moot_sync_deleted == 1`).
    ///
    /// WHY: the tombstone flag routes this record to the tombstone apply path
    /// in `applyInbound` — LWW gate → hard-delete row → persist delete HLC in
    /// `_ck_sync_meta`. Without the flag the receiver would
    /// attempt a normal upsert on an empty values map, creating a phantom row.
    /// Defaults to false for normal (non-delete) records.
    public var isTombstone: Bool = false

    /// Per-column HLC map decoded from `moot_sync_column_hlcs` (B-8).
    ///
    /// Non-nil only for `fieldLevelLWW` records where the sender populated
    /// the column HLC map. Nil on non-fieldLevelLWW records and on records
    /// from older peers that do not support the field (backward-compat).
    /// ApplyInbound uses this map for the `.fieldLevelLWW` policy arm.
    public var columnHLCs: ColumnHLCMap?

    public init(
        table: String,
        rowKey: UUID,
        values: [String: TypedValue],
        syncMeta: SyncMeta,
        isTombstone: Bool = false,
        columnHLCs: ColumnHLCMap? = nil
    ) {
        self.table = table
        self.rowKey = rowKey
        self.values = values
        self.syncMeta = syncMeta
        self.isTombstone = isTombstone
        self.columnHLCs = columnHLCs
    }

    /// HLC of the record — convenience accessor backed by `syncMeta`.
    public var hlc: HLC { syncMeta.hlc }
    /// Schema version — convenience accessor backed by `syncMeta`.
    public var schemaVersion: Int { syncMeta.schemaVersion }
    /// Kit identifier — convenience accessor backed by `syncMeta`.
    public var kitID: String { syncMeta.kitID }
}
