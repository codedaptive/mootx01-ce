// CKRecordMapping+Decode.swift
//
// CKRecordMapping.decode(_:representation:): reads sync metadata and
// application values back from a CKRecord, with its private value decoder.
//
// Over 150 lines: decode(_:representation:) is a single function of about
// 230 lines, kept whole so its fail-closed representation checks read in
// one place.

import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import SubstrateTypes

extension CKRecordMapping {

    /// Decode sync metadata + values from a CKRecord.
    ///
    /// Sets `DecodedRecord.isTombstone = true` when the record carries
    /// `moot_sync_deleted == 1`. Tombstone records are applied through the
    /// standard LWW gate; on a win the row is hard-deleted and the HLC
    /// persists in `_ck_sync_meta`.
    ///
    /// The `representation` parameter controls how `moot_sync_hlc` and
    /// `TypedValue.hlc` columns are decoded. Default `.legacyPacked` reads
    /// the packed `Int64` NSNumber (existing behavior). `.fullWidthV2` requires
    /// a 16-byte `Data` blob and fails closed (`SyncError.decodingFailure`) on:
    /// - packed NSNumber where Data is expected (and vice versa)
    /// - wrong-length Data (not exactly 16 bytes)
    /// - malformed wire bytes
    /// - any TypedValue.hlc column using the wrong representation for the zone
    ///   (mixed-representation record detection)
    public static func decode(
        _ record: CKRecord,
        representation: HLCWireRepresentation = .legacyPacked
    ) throws -> DecodedRecord {
        // Decode moot_sync_hlc with strict representation-awareness.
        // No silent cross-acceptance: legacyPacked rejects 16-byte Data;
        // fullWidthV2 rejects packed NSNumber.
        let hlc: HLC
        switch representation {
        case .legacyPacked:
            // Reject 16-byte Data where packed NSNumber is expected —
            // guards against a legacyPacked decoder accidentally reading
            // a record written by a fullWidthV2 encoder.
            if record[SyncMetadataField.hlc] is Data {
                throw SyncError.decodingFailure(
                    detail: "legacyPacked zone: moot_sync_hlc must be packed NSNumber " +
                            "(48/12/4 Int64); found Data — mixed representation rejected " +
                            "on \(record.recordID.recordName)"
                )
            }
            guard let hlcPacked = (record[SyncMetadataField.hlc] as? NSNumber)?.int64Value else {
                throw SyncError.decodingFailure(
                    detail: "missing \(SyncMetadataField.hlc) on \(record.recordID.recordName)"
                )
            }
            hlc = unpacked(hlcPacked)
        case .fullWidthV2:
            // Reject packed NSNumber where 16-byte Data is expected —
            // guards against a fullWidthV2 decoder accidentally reading
            // a record written by a legacyPacked encoder.
            if record[SyncMetadataField.hlc] is NSNumber {
                throw SyncError.decodingFailure(
                    detail: "fullWidthV2 zone: moot_sync_hlc must be 16-byte Data; " +
                            "found packed NSNumber — mixed representation rejected " +
                            "on \(record.recordID.recordName)"
                )
            }
            guard let hlcData = record[SyncMetadataField.hlc] as? Data else {
                throw SyncError.decodingFailure(
                    detail: "fullWidthV2 zone: missing or wrong-type moot_sync_hlc " +
                            "on \(record.recordID.recordName)"
                )
            }
            guard hlcData.count == 16 else {
                throw SyncError.decodingFailure(
                    detail: "fullWidthV2 zone: moot_sync_hlc Data must be exactly 16 bytes " +
                            "(8 physicalTime LE + 4 logicalCount LE + 4 nodeID LE); " +
                            "got \(hlcData.count) bytes on \(record.recordID.recordName)"
                )
            }
            do {
                // HLC.wireBytes inverse — throws HLCError.invalidWireLength if buffer
                // is not 16 bytes, but we guard above so this is defense in depth.
                hlc = try HLC(wireBytes: [UInt8](hlcData))
            } catch {
                throw SyncError.decodingFailure(
                    detail: "fullWidthV2 zone: moot_sync_hlc malformed wireBytes: \(error) " +
                            "on \(record.recordID.recordName)"
                )
            }
        }
        guard let schemaVersion = (record[SyncMetadataField.schemaVersion] as? NSNumber)?.intValue else {
            throw SyncError.decodingFailure(detail: "missing \(SyncMetadataField.schemaVersion)")
        }
        let kitID = (record[SyncMetadataField.kitID] as? String) ?? ""
        let parts = record.recordType.split(separator: "_", maxSplits: 1)
        let tableName = parts.count > 1 ? String(parts[1]) : record.recordType
        // Reject fabrication: a corrupt recordName must never become a fresh
        // random UUID. A fabricated identity would create a phantom local row
        // that desynchronises on every subsequent sync round — each pull would
        // upsert the same corrupt remote record under a different UUID, growing
        // the local database unboundedly. The caller (pull loop) quarantines the
        // record as a conflict and continues to the next one.
        guard let rowKey = rowKey(recordName: record.recordID.recordName, table: tableName, kitID: kitID) else {
            throw SyncError.corruptRemoteIdentity(recordName: record.recordID.recordName)
        }

        // Detect the tombstone marker. Every canonical metadata key is filtered
        // below so the marker cannot leak into the application schema.
        let isTombstone = (record[SyncTombstone.deletedFieldKey] as? NSNumber)?.intValue == 1

        // Preserve map presence (B-8); malformed metadata must not select row-grain LWW.
        let columnHLCs: ColumnHLCMap?
        if let field = record[SyncMetadataField.columnHLCs] {
            guard let data = field as? Data,
                  let map = try? JSONDecoder().decode(ColumnHLCMap.self, from: data) else {
                throw SyncError.decodingFailure(detail: "malformed \(SyncMetadataField.columnHLCs)")
            }
            columnHLCs = map
        } else {
            columnHLCs = nil
        }

        var values: [String: TypedValue] = [:]
        // Union both channels: the encrypted channel and the plaintext channel.
        // Dual-read: encrypted channel wins when a key appears in both, enabling
        // the server-side transition where plaintext rows coexist with encrypted ones.
        let allDataKeys = Set(record.allKeys()).union(record.encryptedValues.allKeys())
        for key in allDataKeys {
            if SyncMetadataField.isReserved(key) { continue }
            if let any = record.encryptedValues[key] {
                values[key] = try typedValue(from: any)
            } else if let any = record[key] {
                values[key] = try typedValue(from: any)
            } else {
                values[key] = .null
            }
        }

        // Restore lossy TypedValue discriminators from the type-tag map.
        // CKRecord collapses certain discriminators to coarser types on the wire
        // (see record(from:) for the full list). The tag map written at encode time
        // restores the exact discriminator without guessing from runtime value shape.
        // Absent on records from older peers; decoded values remain in their coarser
        // form (backward-compat: existing callers that tolerated .text for uuid columns
        // continue to work).
        if let tagsString = record[SyncMetadataField.typeTags] as? String,
           let tagsData = tagsString.data(using: .utf8),
           let typeTags = try? JSONDecoder().decode([String: String].self, from: tagsData) {
            for (col, tag) in typeTags {
                guard let v = values[col] else { continue }
                switch tag {
                case "uuid":
                    // .uuid was stored as u.uuidString (NSString), decoded as .text(s).
                    // Restore to .uuid(u) using the canonical uuidString round-trip.
                    if case .text(let s) = v, let u = UUID(uuidString: s) {
                        values[col] = .uuid(u)
                    }
                case "bitmap":
                    // .bitmap was stored as NSNumber(Int64), decoded as .int(i).
                    // Restore to .bitmap(i); the numeric value is identical.
                    if case .int(let i) = v {
                        values[col] = .bitmap(i)
                    }
                case "hlc":
                    // TypedValue.hlc column restoration is representation-aware.
                    //
                    // legacyPacked: column was stored as packed(h) — packed Int64 NSNumber.
                    //   typedValue(from:) decoded NSNumber as .int(packed). We unpack back
                    //   to HLC. If .blob is found instead, the record is mixed-representation
                    //   and we fail closed to prevent silent data corruption.
                    //
                    // fullWidthV2: column was stored as Data(h.wireBytes) — 16-byte NSData.
                    //   typedValue(from:) decoded NSData as .blob(data). We reconstruct via
                    //   HLC(wireBytes:). If .int is found instead, the record is mixed-
                    //   representation and we fail closed.
                    //
                    // No silent cross-acceptance in either direction.
                    switch representation {
                    case .legacyPacked:
                        if case .blob = v {
                            // 16-byte Data where packed NSNumber expected.
                            throw SyncError.decodingFailure(
                                detail: "hlc column '\(col)': 16-byte Data found but " +
                                        "legacyPacked representation expected packed NSNumber " +
                                        "— mixed representation rejected"
                            )
                        }
                        if case .int(let packed) = v {
                            values[col] = .hlc(unpacked(packed))
                        }
                    case .fullWidthV2:
                        if case .int = v {
                            // Packed NSNumber (decoded as .int) where 16-byte Data expected.
                            throw SyncError.decodingFailure(
                                detail: "hlc column '\(col)': packed NSNumber (decoded as .int) " +
                                        "found but fullWidthV2 representation expected 16-byte " +
                                        "Data — mixed representation rejected"
                            )
                        }
                        if case .blob(let d) = v {
                            guard d.count == 16 else {
                                throw SyncError.decodingFailure(
                                    detail: "hlc column '\(col)': expected 16-byte Data " +
                                            "(HLC.wireBytes), got \(d.count) bytes"
                                )
                            }
                            do {
                                values[col] = .hlc(try HLC(wireBytes: [UInt8](d)))
                            } catch {
                                throw SyncError.decodingFailure(
                                    detail: "hlc column '\(col)': malformed wireBytes: \(error)"
                                )
                            }
                        }
                    }
                case "json":
                    // .json was stored as NSString (UTF-8) or NSData (non-UTF-8 blob).
                    // Restore .text(s) → .json(s.data) or .blob(d) → .json(d).
                    if case .text(let s) = v, let d = s.data(using: .utf8) {
                        values[col] = .json(d)
                    } else if case .blob(let d) = v {
                        values[col] = .json(d)
                    }
                case "fingerprint":
                    // .fingerprint was stored as 32 bytes of NSData (4 x UInt64 LE).
                    // Restore by reading back the four little-endian UInt64 words.
                    if case .blob(let d) = v, d.count == 32 {
                        let fp = d.withUnsafeBytes { ptr -> Fingerprint256 in
                            func readLE(at byteOffset: Int) -> UInt64 {
                                var raw: UInt64 = 0
                                withUnsafeMutableBytes(of: &raw) { dst in
                                    dst.copyBytes(from: ptr[byteOffset ..< byteOffset + 8])
                                }
                                return UInt64(littleEndian: raw)
                            }
                            return Fingerprint256(
                                block0: readLE(at: 0),
                                block1: readLE(at: 8),
                                block2: readLE(at: 16),
                                block3: readLE(at: 24)
                            )
                        }
                        values[col] = .fingerprint(fp)
                    }
                default:
                    // Unknown tag from a future encoder version. Leave the coarser
                    // discriminator in place (forward-compat: do not crash).
                    break
                }
            }
        }

        return DecodedRecord(
            table: tableName,
            rowKey: rowKey,
            values: values,
            syncMeta: SyncMeta(hlc: hlc, schemaVersion: schemaVersion, kitID: kitID),
            isTombstone: isTombstone,
            columnHLCs: columnHLCs
        )
    }

    private static func typedValue(from any: __CKRecordObjCValue) throws -> TypedValue {
        // CKRecord values are NS-bridged Objective-C objects.
        if let n = any as? NSNumber {
            // Distinguish bool / int / float by ObjC type encoding.
            let t = String(cString: n.objCType)
            switch t {
            case "c", "B": return .bool(n.boolValue)
            case "f", "d": return .float(n.doubleValue)
            default: return .int(n.int64Value)
            }
        }
        if let s = any as? String {
            return .text(s)
        }
        if let d = any as? Date {
            return .timestamp(d)
        }
        if let data = any as? Data {
            return .blob(data)
        }
        return .null
    }
}
