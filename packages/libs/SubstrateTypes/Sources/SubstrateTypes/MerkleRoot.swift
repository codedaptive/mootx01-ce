// MerkleRoot.swift
//
// Typed 32-byte root hash of an interior node's children per
// node-tree integrity. MerkleRoot is semantically distinct from
// ContentHash — a root summarizes a subtree of children's
// hashes, a content hash summarizes one leaf payload. The type
// system prevents substituting one for the other.

import Foundation

/// 32-byte Merkle root hash of a subtree (room, wing, or estate).
///
/// MerkleRoot is the substrate's per-node integrity summary.
/// It is NOT a content hash; see `ContentHash` for the leaf
/// payload digest.
public struct MerkleRoot: Hashable, Sendable, Codable, CustomStringConvertible {

    /// Raw 32-byte storage. Private to enforce fixed size.
    private var storage: [UInt8]

    /// Creates a MerkleRoot from exactly 32 bytes.
    public init(bytes: [UInt8]) {
        precondition(bytes.count == 32,
                     "MerkleRoot requires exactly 32 bytes")
        self.storage = bytes
    }

    /// The raw 32 bytes of the root hash.
    public var bytes: [UInt8] { storage }

    // MARK: - Named constants

    /// Root hash of an empty subtree (a node with no live children).
    ///
    /// SHA-256 of the bare INTERIOR domain tag byte (0x01).
    /// Per the I-30 layering constraint, this is a byte literal —
    /// SubstrateTypes (layer 1) cannot import SubstrateKernel
    /// (layer 2) to compute it at runtime. The Swift value is pinned by
    /// MerkleRootTests.emptyConstant; the Rust port pins the same bytes in
    /// an in-crate test.
    public static let empty = MerkleRoot(bytes: [
        0x4b, 0xf5, 0x12, 0x2f, 0x34, 0x45, 0x54, 0xc5,
        0x3b, 0xde, 0x2e, 0xbb, 0x8c, 0xd2, 0xb7, 0xe3,
        0xd1, 0x60, 0x0a, 0xd6, 0x31, 0xc3, 0x85, 0xa5,
        0xd7, 0xcc, 0xe2, 0x3c, 0x77, 0x85, 0x45, 0x9a,
    ])

    // MARK: - Hex display

    /// Lowercase hex string representation of the 32 bytes.
    public var hexString: String {
        storage.map { String(format: "%02x", $0) }.joined()
    }

    /// Same text as `hexString`.
    public var description: String { hexString }

    // MARK: - Codable

    /// Decodes exactly 64 UTF-8 bytes, each an ASCII hex digit in either case.
    /// Checks byte length first (`invalidHexLength`), then digits
    /// (`invalidHexCharacter`); signs, whitespace and non-ASCII are rejected.
    public init(from decoder: Decoder) throws {
        let container = try decoder.singleValueContainer()
        let hex = Array(try container.decode(String.self).utf8)
        guard hex.count == 64 else {
            throw MerkleRootError.invalidHexLength(hex.count)
        }
        // ASCII digit ranges are translated to nibble values 0...15.
        let digits = try hex.map { digit throws -> UInt8 in
            switch digit {
            case 48...57: return digit - 48
            case 65...70: return digit - 55
            case 97...102: return digit - 87
            default: throw MerkleRootError.invalidHexCharacter
            }
        }
        // Only ASCII 0-9, A-F and a-f reach the byte-pair assembly.
        self.storage = stride(from: 0, to: 64, by: 2).map {
            (digits[$0] << 4) | digits[$0 + 1]
        }
    }

    /// Encodes as the lowercase hex string from `hexString`.
    public func encode(to encoder: Encoder) throws {
        var container = encoder.singleValueContainer()
        try container.encode(hexString)
    }
}

/// Errors for MerkleRoot construction from external input.
public enum MerkleRootError: Error, Sendable {
    /// The input was not 64 UTF-8 bytes. Carries the byte length received.
    case invalidHexLength(Int)
    /// The input contained a byte outside ASCII 0-9, A-F and a-f.
    case invalidHexCharacter
}
