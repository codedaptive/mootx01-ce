// BasisWriter.swift
//
// The writing half of the basis codec; the byte format is documented in
// basisFormatVersion.swift.

import Foundation
import CorpusKit

/// Append-only little-endian byte writer for basis serialization.
///
/// Every primitive is appended in the fixed little-endian layout
/// documented at the top of basisFormatVersion.swift. The writer holds no provider
/// knowledge — providers compose their blob from these primitives.
public struct BasisWriter {

    /// Accumulated bytes. Read out via `data` when the blob is complete.
    private(set) var bytes: [UInt8] = []

    public init() {}

    /// The serialized bytes accumulated so far.
    public var data: Data { Data(bytes) }

    /// Append a single raw byte (used for the format-version tag).
    public mutating func writeByte(_ b: UInt8) {
        bytes.append(b)
    }

    /// Append the 4 ASCII magic bytes that identify a provider's blob.
    /// Precondition: `magic` is exactly 4 ASCII bytes.
    public mutating func writeMagic(_ magic: [UInt8]) {
        precondition(magic.count == 4, "BasisWriter.writeMagic: magic must be exactly 4 bytes")
        bytes.append(contentsOf: magic)
    }

    /// Append a UInt32 in little-endian order (low byte first).
    public mutating func writeU32(_ v: UInt32) {
        bytes.append(UInt8(v & 0xFF))
        bytes.append(UInt8((v >> 8) & 0xFF))
        bytes.append(UInt8((v >> 16) & 0xFF))
        bytes.append(UInt8((v >> 24) & 0xFF))
    }

    /// Append a UInt64 in little-endian order (low byte first).
    public mutating func writeU64(_ v: UInt64) {
        var x = v
        for _ in 0..<8 {
            bytes.append(UInt8(x & 0xFF))
            x >>= 8
        }
    }

    /// Append a Float32 as its IEEE-754 bit pattern, little-endian.
    /// Using `bitPattern` guarantees -0.0, NaN, and subnormals round-trip
    /// exactly and match Rust's `f32::to_le_bytes`.
    public mutating func writeF32(_ v: Float) {
        writeU32(v.bitPattern)
    }

    /// Append a UTF-8 string: UInt32 LE byte-length prefix, then the bytes.
    public mutating func writeString(_ s: String) {
        let utf8 = Array(s.utf8)
        writeU32(UInt32(utf8.count))
        bytes.append(contentsOf: utf8)
    }

    /// Append a Float vector: UInt32 LE count, then each Float32.
    public mutating func writeFloatArray(_ a: [Float]) {
        writeU32(UInt32(a.count))
        for x in a { writeF32(x) }
    }

    /// Append a Float matrix: UInt32 LE row count, then each row as a
    /// length-prefixed Float vector (rows may be ragged; each carries its
    /// own length, so jagged matrices round-trip faithfully).
    public mutating func writeFloatMatrix(_ m: [[Float]]) {
        writeU32(UInt32(m.count))
        for row in m { writeFloatArray(row) }
    }

    /// Append a String→[Float] map in lexicographically ascending key
    /// order (UTF-8 byte order). Sorting is REQUIRED for cross-port byte
    /// identity: Dictionary iteration order is unspecified, so the keys
    /// are sorted before emission so Swift and Rust agree byte-for-byte.
    public mutating func writeStringFloatVectorMap(_ map: [String: [Float]]) {
        // Sort by the key's UTF-8 byte sequence. Swift String's default
        // `<` is Unicode-canonical, NOT raw byte order; the Rust port sorts
        // by raw bytes. To agree, both ports sort by the UTF-8 byte array.
        let sortedKeys = map.keys.sorted { lhsLess($0, $1) }
        writeU32(UInt32(sortedKeys.count))
        for key in sortedKeys {
            writeString(key)
            writeFloatArray(map[key]!)
        }
    }

    /// Append a String→UInt32 map (term → vocabulary index), sorted by the
    /// key's UTF-8 bytes (same ordering rule as the float-vector map).
    public mutating func writeStringU32Map(_ map: [String: Int]) {
        let sortedKeys = map.keys.sorted { lhsLess($0, $1) }
        writeU32(UInt32(sortedKeys.count))
        for key in sortedKeys {
            writeString(key)
            writeU32(UInt32(map[key]!))
        }
    }

    /// Append a String→Float32 map (term → scalar weight, e.g. an IDF
    /// table), sorted by the key's UTF-8 bytes — the same ordering rule as
    /// the other map writers, so both ports emit identical bytes.
    public mutating func writeStringF32Map(_ map: [String: Float]) {
        let sortedKeys = map.keys.sorted { lhsLess($0, $1) }
        writeU32(UInt32(sortedKeys.count))
        for key in sortedKeys {
            writeString(key)
            writeF32(map[key]!)
        }
    }

    /// Lexicographic comparison of two strings by their raw UTF-8 bytes.
    /// This matches Rust's `Ord for str` (which compares by bytes), so the
    /// two ports emit map entries in the identical order.
    private func lhsLess(_ a: String, _ b: String) -> Bool {
        let ab = Array(a.utf8)
        let bb = Array(b.utf8)
        let n = min(ab.count, bb.count)
        var i = 0
        while i < n {
            if ab[i] != bb[i] { return ab[i] < bb[i] }
            i += 1
        }
        return ab.count < bb.count
    }
}
