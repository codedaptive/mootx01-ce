// RowKeyDerivation+Composite.swift
//
// Deterministic `RowKey` minting for composite (multi-column) primary keys
// whose first column is not a UUID. Every backend announces the insert of such
// a row under this key, so two stores writing the same composite key values
// agree on it; SQLite and PostgreSQL announce no update or delete of it (K-639).
//
// Encoding v1, the cross-port contract (the Rust twin in `persistence_kit`
// must produce identical bytes; `sharedVectorCompositeRowKey` pins them):
//   input    = DOMAIN || field(v1) || ... || field(vn), primary-key order,
//              a column absent from the values encoded as `.null`
//   DOMAIN   = "PersistenceKit.compositeRowKey.v1" || 0x00
//   field(v) = tag || UInt64 BE payload length || payload
// The length prefix keeps ("a:b", "c") and ("a", "b:c") apart, and the tag
// keeps `.int(1)` and `.text("1")` apart.

import Foundation
import SubstrateTypes

extension RowKeyDerivation {

    /// The `RowKey` for a row of a composite primary key: the first 16 bytes of
    /// SHA-256 over encoding v1 of `primaryKey`'s values, with the version and
    /// variant bits `deterministicRowKey(from:)` sets.
    public static func compositeRowKey(primaryKey: [String], values: [String: TypedValue]) -> RowKey {
        var input = Array("PersistenceKit.compositeRowKey.v1".utf8) + [0x00]
        for column in primaryKey {
            appendField(values[column] ?? .null, to: &input)
        }
        return rowKey(fromDigest: SHA256.hash(input))
    }

    /// Version nibble 5 in byte 6 and variant bits 10 in byte 8 over the first
    /// 16 bytes of `digest`; shared with `deterministicRowKey(from:)`.
    static func rowKey(fromDigest digest: [UInt8]) -> RowKey {
        var bytes = Array(digest.prefix(16))
        bytes[6] = (bytes[6] & 0x0F) | 0x50
        bytes[8] = (bytes[8] & 0x3F) | 0x80
        return UUID(uuid: (
            bytes[0], bytes[1], bytes[2], bytes[3],
            bytes[4], bytes[5], bytes[6], bytes[7],
            bytes[8], bytes[9], bytes[10], bytes[11],
            bytes[12], bytes[13], bytes[14], bytes[15]
        ))
    }

    private static func appendField(_ value: TypedValue, to out: inout [UInt8]) {
        let (tag, payload) = encoded(value)
        out.append(tag)
        out += bigEndian(UInt64(payload.count))
        out += payload
    }

    private static func encoded(_ value: TypedValue) -> (UInt8, [UInt8]) {
        switch value {
        case .null: return (0x00, [])
        case .bool(let b): return (0x01, [b ? 0x01 : 0x00])
        case .int(let i): return (0x02, bigEndian(i))
        case .bitmap(let i): return (0x03, bigEndian(i))
        case .float(let d): return (0x04, bigEndian(canonicalBits(d)))
        case .text(let s): return (0x05, Array(s.utf8))
        case .blob(let data): return (0x06, Array(data))
        case .uuid(let u): return (0x07, withUnsafeBytes(of: u.uuid) { Array($0) })
        case .timestamp(let date): return (0x08, bigEndian(ISO8601.epochMilliseconds(from: date)))
        case .json(let data): return (0x09, Array(data))
        case .hlc(let h):
            return (0x0A, bigEndian(h.physicalTime) + bigEndian(h.logicalCount) + bigEndian(h.nodeID))
        case .fingerprint(let f):
            return (0x0B, bigEndian(f.block0) + bigEndian(f.block1) + bigEndian(f.block2) + bigEndian(f.block3))
        case .array(let elements):
            var payload: [UInt8] = []
            for element in elements { appendField(element, to: &payload) }
            return (0x0C, payload)
        }
    }

    /// -0.0 encodes as +0.0 and every NaN as the one quiet NaN, so values
    /// that compare equal (or are all NaN) give one key.
    private static func canonicalBits(_ d: Double) -> UInt64 {
        if d.isNaN { return 0x7FF8_0000_0000_0000 }
        return d == 0 ? 0 : d.bitPattern
    }

    private static func bigEndian<T: FixedWidthInteger>(_ value: T) -> [UInt8] {
        withUnsafeBytes(of: value.bigEndian) { Array($0) }
    }
}
