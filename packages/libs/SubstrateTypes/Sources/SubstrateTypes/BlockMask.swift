// BlockMask.swift
//

// Typed bitmask over the four Fingerprint256 blocks, passed to
// Hamming.distance / Hamming.similarity and HammingNN.topK. One
// byte, zero allocation, branchless contains() check.
//
// The four blocks correspond to the cookbook §3 factorization:
//
//   block0 — Bitmap-LSH       (§3.2)
//   block1 — Lattice-LSH      (§3.3)
//   block2 — Lineage+Temporal (§3.4)
//   block3 — Channel+Source   (§3.5)
//
// Lens citations:
//   APL — mask-and-AND idiom over fixed-width array
//   Clojure — value-semantic typed parameter
//   consumer-side analysis — a Set<Int> per-call allocation is a
//                            hot-path cost in HammingNN.

import Foundation

/// Selects which of the four Fingerprint256 blocks a distance or search reads.
public struct BlockMask: OptionSet, Sendable, Hashable, Codable {
    /// Bit set: bit 0 is block0 and bit 3 is block3. Bits 4-7 have no
    /// meaning, and `init(rawValue:)` does not reject them.
    public let rawValue: UInt8
    /// Creates a mask from raw bits.
    @inlinable public init(rawValue: UInt8) { self.rawValue = rawValue }

    /// Block 0 (Bitmap-LSH, cookbook § 3.2).
    public static let block0 = BlockMask(rawValue: 0b0001)
    /// Block 1 (Lattice-LSH, cookbook § 3.3).
    public static let block1 = BlockMask(rawValue: 0b0010)
    /// Block 2 (Lineage and Temporal, cookbook § 3.4).
    public static let block2 = BlockMask(rawValue: 0b0100)
    /// Block 3 (Channel and Source, cookbook § 3.5).
    public static let block3 = BlockMask(rawValue: 0b1000)

    /// All four blocks selected — the common case.
    public static let all:  BlockMask = [.block0, .block1, .block2, .block3]
    /// No blocks selected — distance over this returns 0.
    public static let none: BlockMask = []

    /// Number of blocks selected (0...4). Used by Hamming.similarity
    /// to compute the maximum-distance denominator.
    @inlinable public var blockCount: Int {
        return Int(rawValue.nonzeroBitCount)
    }
}
