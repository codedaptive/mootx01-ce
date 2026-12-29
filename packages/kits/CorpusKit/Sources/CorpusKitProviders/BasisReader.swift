// BasisReader.swift
//
// The reading half of the basis codec; the byte format is documented in
// basisFormatVersion.swift. Collection reads: BasisReader+Collections.swift.

import Foundation
import CorpusKit

/// Sequential little-endian byte reader for basis deserialization.
///
/// Every read advances a cursor and bounds-checks against the buffer.
/// A read past the end throws `CorpusKitError.decodingFailure` — there is
/// NO force-unwrap and NO out-of-bounds crash on a truncated blob.
public struct BasisReader {

    private let bytes: [UInt8]
    private var cursor: Int = 0

    public init(_ data: Data) {
        self.bytes = [UInt8](data)
    }

    /// Number of unread bytes remaining.
    public var remaining: Int { bytes.count - cursor }

    /// Read a single raw byte, or throw if the buffer is exhausted.
    public mutating func readByte() throws -> UInt8 {
        guard cursor + 1 <= bytes.count else {
            throw CorpusKitError.decodingFailure("BasisReader: truncated blob reading byte at offset \(cursor)")
        }
        let b = bytes[cursor]
        cursor += 1
        return b
    }

    /// Read 4 magic bytes and verify they equal `expected`. Throws on
    /// truncation or magic mismatch (wrong provider / corrupted header).
    public mutating func expectMagic(_ expected: [UInt8]) throws {
        guard cursor + 4 <= bytes.count else {
            throw CorpusKitError.decodingFailure("BasisReader: truncated blob reading magic")
        }
        let got = Array(bytes[cursor..<cursor + 4])
        cursor += 4
        guard got == expected else {
            throw CorpusKitError.decodingFailure(
                "BasisReader: magic mismatch — expected \(expected), got \(got)")
        }
    }

    /// Read the format-version byte and verify it is `expected`. An unknown
    /// version is rejected so a future on-disk format is never silently
    /// misread (the open-path gate relies on this).
    public mutating func expectVersion(_ expected: UInt8) throws {
        let v = try readByte()
        guard v == expected else {
            throw CorpusKitError.decodingFailure(
                "BasisReader: unsupported format version \(v) (expected \(expected))")
        }
    }

    /// Read a little-endian UInt32, or throw on truncation.
    public mutating func readU32() throws -> UInt32 {
        guard cursor + 4 <= bytes.count else {
            throw CorpusKitError.decodingFailure("BasisReader: truncated blob reading u32 at offset \(cursor)")
        }
        let b0 = UInt32(bytes[cursor])
        let b1 = UInt32(bytes[cursor + 1]) << 8
        let b2 = UInt32(bytes[cursor + 2]) << 16
        let b3 = UInt32(bytes[cursor + 3]) << 24
        cursor += 4
        return b0 | b1 | b2 | b3
    }

    /// Read a little-endian UInt64, or throw on truncation.
    public mutating func readU64() throws -> UInt64 {
        guard cursor + 8 <= bytes.count else {
            throw CorpusKitError.decodingFailure("BasisReader: truncated blob reading u64 at offset \(cursor)")
        }
        var v: UInt64 = 0
        for i in 0..<8 {
            v |= UInt64(bytes[cursor + i]) << (8 * i)
        }
        cursor += 8
        return v
    }

    /// Read a Float32 from its little-endian IEEE-754 bit pattern.
    public mutating func readF32() throws -> Float {
        Float(bitPattern: try readU32())
    }

    /// Read a UTF-8 string (UInt32 LE length prefix, then bytes).
    public mutating func readString() throws -> String {
        let len = Int(try readU32())
        guard cursor + len <= bytes.count else {
            throw CorpusKitError.decodingFailure("BasisReader: truncated blob reading string of length \(len)")
        }
        let slice = Array(bytes[cursor..<cursor + len])
        cursor += len
        guard let s = String(bytes: slice, encoding: .utf8) else {
            throw CorpusKitError.decodingFailure("BasisReader: invalid UTF-8 in string")
        }
        return s
    }
}
