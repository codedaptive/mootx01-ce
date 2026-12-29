// SyncMeta.swift
//
// Sync metadata decoded from a CKRecord by CKRecordMapping.decode.

import SubstrateTypes

/// Sync metadata extracted from the `moot_sync_*` fields of a CKRecord.
/// Carried separately from `values` so `values` remains clean
/// (no `moot_sync_*` keys) while the engine retains the metadata needed
/// for conflict resolution and durable HLC persistence.
public struct SyncMeta: Sendable {
    public let hlc: HLC
    public let schemaVersion: Int
    public let kitID: String
}
