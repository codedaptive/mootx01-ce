// CKRecordMapping+Record.swift
//
// CKRecordMapping.record(from:...): converts a PersistenceKit row to a
// CKRecord carrying the canonical sync metadata fields.

import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import SubstrateTypes

extension CKRecordMapping {

    /// Convert a row to a CKRecord. Reserved field names
    /// (`SyncMetadataField.all`)
    /// carry sync metadata so the receiver can apply conflict policy, schema check,
    /// and restore exact TypedValue discriminators after CKRecord round-trip.
    ///
    /// - Parameters:
    ///   - columnHLCs: Per-column HLC map for `fieldLevelLWW` records. Every
    ///     non-nil map, including an empty map, is encoded as a JSON blob in
    ///     `moot_sync_column_hlcs`. Nil omits the field and selects row-grain LWW.
    ///   - representation: Controls how `moot_sync_hlc` and `TypedValue.hlc`
    ///     columns are encoded. Default `.legacyPacked` preserves byte-identical
    ///     behavior for all existing zones. Use `.fullWidthV2` only for zones
    ///     explicitly declared with that representation in their manifest.
    public static func record(
        from values: [String: TypedValue],
        table: String,
        rowKey: UUID,
        hlc: HLC,
        schemaVersion: Int,
        kitID: String,
        zone: CKRecordZone.ID,
        columnHLCs: ColumnHLCMap? = nil,
        encryptedColumns: Set<String> = [],
        representation: HLCWireRepresentation = .legacyPacked,
        tableScopedRecordIDs: Bool = false
    ) throws -> CKRecord {
        let recordID = tableScopedRecordIDs ? scopedRecordID(rowKey: rowKey, table: table, kitID: kitID, zone: zone)
            : recordID(rowKey: rowKey, zone: zone)
        let record = CKRecord(recordType: recordType(kitID: kitID, table: table), recordID: recordID)

        if let reservedKey = values.keys.first(where: SyncMetadataField.isReserved) {
            throw SyncError.encodingFailure(
                detail: "application column '\(reservedKey)' uses reserved CloudKit metadata namespace \(SyncMetadataField.namespacePrefix)"
            )
        }

        // Collect type tags for CKRecord-lossy discriminators BEFORE assigning values.
        // CKRecord does not carry Swift type metadata, so certain discriminators collapse
        // to coarser types on the wire:
        //   .uuid        → NSString → decoded as .text (uuidString value preserved)
        //   .bitmap      → NSNumber(Int64) → decoded as .int (same ObjC type as .int)
        //   .hlc         → NSNumber(Int64, packed) → decoded as .int (packed value)
        //   .json        → NSString or NSData → decoded as .text or .blob
        //   .fingerprint → NSData (32 bytes) → decoded as .blob
        // The moot_sync_type_tags map restores exact discriminators at decode time without
        // guessing. Non-lossy cases (.null, .bool, .int, .float, .text, .blob,
        // .timestamp) round-trip with the correct discriminator and need no tag.
        var typeTags: [String: String] = [:]
        for (key, value) in values {
            switch value {
            case .uuid:        typeTags[key] = "uuid"
            case .bitmap:      typeTags[key] = "bitmap"
            case .hlc:         typeTags[key] = "hlc"
            case .json:        typeTags[key] = "json"
            case .fingerprint: typeTags[key] = "fingerprint"
            default:           break
            }
        }

        for (key, value) in values {
            // Declared columns go through the encrypted channel; all others stay plaintext.
            // encryptedValues is itself a CKRecord, so assign() works unchanged.
            let target = encryptedColumns.contains(key) ? record.encryptedValues : record
            try assign(value: value, to: target, forKey: key, representation: representation)
        }
        // Sync metadata fields use client-writable names from one canonical vocabulary.
        // Representation-aware encoding — must match the zone's manifest declaration
        // so the receiving decode() path can read the correct type.
        switch representation {
        case .legacyPacked:
            // Legacy 48/12/4 packed Int64. Byte-identical to all existing zones.
            // logicalCount above 4095 silently truncates under this representation.
            record[SyncMetadataField.hlc] = packed(hlc) as NSNumber
        case .fullWidthV2:
            // Lossless 16-byte wire format: 8 bytes physicalTime LE, 4 bytes
            // logicalCount LE, 4 bytes nodeID LE. No component is truncated.
            record[SyncMetadataField.hlc] = Data(hlc.wireBytes) as NSData
        }
        record[SyncMetadataField.schemaVersion] = NSNumber(value: schemaVersion)
        record[SyncMetadataField.kitID] = kitID as NSString
        // A live save clears the tombstone marker EXPLICITLY. Pushes save with
        // `.changedKeys`, so a key this record never sets keeps whatever the
        // server holds: a live upsert that reuses the record ID of an earlier
        // delete (a newer write after a delete, which the HLC guards admit)
        // would merge its values and HLC onto the stored `moot_sync_deleted =
        // 1` and decode as a tombstone carrying the live HLC. Writing 0 marks
        // the key changed and overwrites the stale 1; `tombstoneRecord` keeps
        // writing 1. No lifecycle decision is made here — the write was
        // admitted before it was serialized.
        record[SyncTombstone.deletedFieldKey] = NSNumber(value: 0)
        // An empty map is still column-grain; only nil omits the field (B-8).
        if let map = columnHLCs {
            record[SyncMetadataField.columnHLCs] = try JSONEncoder().encode(map) as NSData
        }
        // moot_sync_type_tags: compact JSON map from column name → discriminator string.
        // Carries only the lossy discriminators listed above; omitted when all present
        // column discriminators round-trip cleanly so non-lossy records stay compact.
        // The canonical metadata set ensures decode() filters this field from app data
        // without treating unrelated application columns as reserved by prefix.
        if !typeTags.isEmpty,
           let tagsData = try? JSONEncoder().encode(typeTags),
           let tagsString = String(data: tagsData, encoding: .utf8) {
            record[SyncMetadataField.typeTags] = tagsString as NSString
        }
        return record
    }
}
