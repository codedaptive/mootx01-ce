// CKRecordMapping+Assign.swift
//
// CKRecordMapping.assign: writes one TypedValue to a CKRecord key-value
// target, used by record(from:...).

import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import SubstrateTypes

extension CKRecordMapping {

    /// Assign one `TypedValue` to a CKRecord key-value target.
    ///
    /// The `representation` parameter controls how `TypedValue.hlc` columns
    /// are stored. `.legacyPacked` uses the packed Int64 NSNumber (48/12/4
    /// bit layout — logicalCount >4095 truncates silently). `.fullWidthV2`
    /// uses `Data(HLC.wireBytes)` — 16 bytes, fully lossless. Must match the
    /// zone's manifest declaration; the matching decode() path reads the same
    /// type and rejects the opposite form (fail-closed mixed-representation
    /// detection).
    static func assign(
        value: TypedValue,
        to record: any CKRecordKeyValueSetting,
        forKey key: String,
        representation: HLCWireRepresentation = .legacyPacked
    ) throws {
        switch value {
        case .null:
            record[key] = nil
        case .bool(let b):
            record[key] = NSNumber(value: b)
        case .int(let i):
            record[key] = NSNumber(value: i)
        case .bitmap(let i):
            record[key] = NSNumber(value: i)
        case .float(let f):
            record[key] = NSNumber(value: f)
        case .text(let s):
            record[key] = s as NSString
        case .blob(let d):
            record[key] = d as NSData
        case .uuid(let u):
            record[key] = u.uuidString as NSString
        case .timestamp(let d):
            record[key] = d as NSDate
        case .json(let d):
            // Store as text for queryability; decoder maps the CloudKit string
            // back to .text, not .json — the .json discriminator is not carried.
            if let s = String(data: d, encoding: .utf8) {
                record[key] = s as NSString
            } else {
                record[key] = d as NSData
            }
        case .hlc(let h):
            // Representation-aware HLC encoding for TypedValue.hlc columns.
            // legacyPacked: 48/12/4 Int64 NSNumber — logicalCount >4095 truncates.
            // fullWidthV2: Data(HLC.wireBytes) — 16 bytes lossless.
            // The decode() type-tag "hlc" path reads the symmetric form and
            // fails closed if the opposing type is found (mixed-representation guard).
            switch representation {
            case .legacyPacked:
                record[key] = packed(h) as NSNumber
            case .fullWidthV2:
                record[key] = Data(h.wireBytes) as NSData
            }
        case .fingerprint(let fp):
            // 32 bytes (4 x UInt64 little-endian).
            var data = Data(capacity: 32)
            withUnsafeBytes(of: fp.block0.littleEndian) { data.append(contentsOf: $0) }
            withUnsafeBytes(of: fp.block1.littleEndian) { data.append(contentsOf: $0) }
            withUnsafeBytes(of: fp.block2.littleEndian) { data.append(contentsOf: $0) }
            withUnsafeBytes(of: fp.block3.littleEndian) { data.append(contentsOf: $0) }
            record[key] = data as NSData
        case .array:
            // Arrays are not supported in CKRecord encoding.
            throw SyncError.encodingFailure(detail: "array TypedValue not supported in CKRecord yet")
        }
    }
}
