// CKRecordMapping.swift
//
// Generic mapper between PersistenceKit rows ([String: TypedValue])
// and CKRecord objects. Driven by SyncManifest; no per-entity
// hardcoded mapping. Each table contributes one record type
// (CKRecord.recordType = manifest.kitID + "_" + table.name).

import Foundation
import CloudKit
import ConvergenceKit
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// CI catches drift four ways. See packages/libs/Substrate{Types,
// Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes

public enum CKRecordMapping {

    /// Build a CKRecord.recordType from kitID + table name.
    /// Format: kitID + "_" + tableName. Both must be CloudKit-safe
    /// (alphanumeric and underscore); callers are responsible.
    public static func recordType(kitID: String, table: String) -> String {
        "\(kitID)_\(table)"
    }

    /// Build a CKRecord.ID for a row in the given zone.
    public static func recordID(rowKey: UUID, zone: CKRecordZone.ID) -> CKRecord.ID {
        CKRecord.ID(recordName: rowKey.uuidString, zoneID: zone)
    }

    /// Table identity is part of the new-zone record name, not the domain UUID.
    public static func scopedRecordID(rowKey: UUID, table: String, kitID: String,
                                      zone: CKRecordZone.ID) -> CKRecord.ID {
        CKRecord.ID(recordName: recordType(kitID: kitID, table: table) + "/" + rowKey.uuidString, zoneID: zone)
    }

    public static func rowKey(recordName: String, table: String, kitID: String) -> UUID? {
        if let legacy = UUID(uuidString: recordName) { return legacy }
        let prefix = recordType(kitID: kitID, table: table) + "/"
        guard recordName.hasPrefix(prefix) else { return nil }
        return UUID(uuidString: String(recordName.dropFirst(prefix.count)))
    }

    /// Build a tombstone CKRecord for a delete event.
    ///
    /// WHY a tombstone CKRecord instead of CKRecord.ID deletion:
    /// CKRecord.ID deletions carry no record type, so the pull path cannot
    /// route them to the manifest table; they would fan out to every
    /// non-pushOnly table. A typed tombstone CKRecord encodes the table name
    /// in its `recordType` (`kitID_tableName`), which gives the pull path the
    /// routing it needs. The delete HLC is stored in `moot_sync_hlc`, so the
    /// receiver applies the same LWW gate as for upserts. The receiver also
    /// persists the HLC in `_ck_sync_meta` after hard-deleting the row, which
    /// is the stale-resurrect guard.
    ///
    /// The `representation` parameter controls how `moot_sync_hlc` is
    /// encoded: `.legacyPacked` uses the packed `Int64` NSNumber (existing
    /// behavior, default); `.fullWidthV2` uses `Data(HLC.wireBytes)` —
    /// 16 bytes, fully lossless. Must match the zone's manifest declaration.
    public static func tombstoneRecord(
        rowKey: UUID,
        table: String,
        kitID: String,
        deleteHLC: HLC,
        schemaVersion: Int,
        zone: CKRecordZone.ID,
        representation: HLCWireRepresentation = .legacyPacked,
        tableScopedRecordIDs: Bool = false
    ) -> CKRecord {
        let id = tableScopedRecordIDs ? scopedRecordID(rowKey: rowKey, table: table, kitID: kitID, zone: zone)
            : recordID(rowKey: rowKey, zone: zone)
        let record = CKRecord(recordType: recordType(kitID: kitID, table: table), recordID: id)
        // Tombstone marker: receiver detects moot_sync_deleted == 1 and routes through
        // the tombstone apply path rather than a normal upsert.
        record[SyncTombstone.deletedFieldKey] = NSNumber(value: 1)
        // Delete HLC: lets the receiver gate against stale resurrections via the
        // standard LWW comparison and persist the HLC in _ck_sync_meta after delete.
        // Representation-aware encoding — must match the zone's manifest declaration
        // so the receiving decode() path can read the correct type.
        switch representation {
        case .legacyPacked:
            // Legacy 48/12/4 packed Int64. Byte-identical to all existing zones.
            // logicalCount above 4095 silently truncates under this representation.
            record[SyncMetadataField.hlc] = packed(deleteHLC) as NSNumber
        case .fullWidthV2:
            // Lossless 16-byte wire format: 8 bytes physicalTime LE, 4 bytes
            // logicalCount LE, 4 bytes nodeID LE. No component is truncated.
            record[SyncMetadataField.hlc] = Data(deleteHLC.wireBytes) as NSData
        }
        record[SyncMetadataField.schemaVersion] = NSNumber(value: schemaVersion)
        record[SyncMetadataField.kitID] = kitID as NSString
        return record
    }

    /// Pack an HLC into Int64 (sortable, fits in CKRecord NSNumber).
    /// Layout: 48 bits physical, 12 bits logical, 4 bits node.
    static func packed(_ hlc: HLC) -> Int64 {
        let p = UInt64(bitPattern: hlc.physicalTime) & 0xFFFF_FFFF_FFFF
        let l = UInt64(UInt32(bitPattern: hlc.logicalCount) & 0xFFF)
        let n = UInt64(UInt32(bitPattern: hlc.nodeID) & 0xF)
        return Int64(bitPattern: (p << 16) | (l << 4) | n)
    }

    static func unpacked(_ i: Int64) -> HLC {
        let packed = UInt64(bitPattern: i)
        let physical = Int64(packed >> 16)
        let logical = Int32(truncatingIfNeeded: (packed >> 4) & 0xFFF)
        let node = Int32(truncatingIfNeeded: packed & 0xF)
        return HLC(physicalTime: physical, logicalCount: logical, nodeID: node)
    }
}
