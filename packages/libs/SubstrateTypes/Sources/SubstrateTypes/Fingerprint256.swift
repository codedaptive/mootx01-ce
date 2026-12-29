// Fingerprint256.swift
//
// 256-bit epistemic fingerprint per
// docs/engineering/GENIUSLOCUS_ENGINEERING_COOKBOOK.md
// § 3.1.
//
// The fingerprint is the substrate's universal coordinate system
// for STRUCTURAL similarity, distinct from the lattice anchor
// (which is the universal coordinate system for TOPIC similarity).
// Hamming distance over fingerprints is the cognition tier's
// primary structural-similarity primitive.
//
// Four 64-bit blocks, each a SimHash over a different aspect of
// the row:
//
//   block0 (bits 0–63)    Bitmap-LSH      § 3.2
//   block1 (bits 64–127)  Lattice-LSH     § 3.3
//   block2 (bits 128–191) Lineage+Temp    § 3.4
//   block3 (bits 192–255) Channel+Source  § 3.5
//
// Hamming distance over the full fingerprint is the sum of
// per-block Hamming distances. Per-block distance answers a more
// targeted similarity question (e.g. "same topic neighborhood"
// independent of temporal block).
//
// I-17 (cross-noun fingerprint compatibility): every noun type
// produces fingerprints in this same four-block structure under
// the same per-block hyperplane families. Missing fields fill
// with a deterministic null sub-hash so Hamming distance remains
// well-defined across pairs of noun types.

import Foundation

/// 256-bit row fingerprint, four 64-bit blocks.
///
/// `block0` carries Bitmap-LSH, `block1` Lattice-LSH, `block2`
/// Lineage+Temporal, `block3` Channel+Source. See cookbook § 3
/// for block-by-block construction rules.
///
/// Equality, hashing, and Codable conformance are synthesized from the
/// four `UInt64` components. `wireBytes` is the 32-byte little-endian
/// form, block 0 first.
public struct Fingerprint256: Hashable, Sendable, Codable {
    /// Bitmap-LSH block, bits 0–63.
    public var block0: UInt64
    /// Lattice-LSH block, bits 64–127.
    public var block1: UInt64
    /// Lineage+Temporal block, bits 128–191.
    public var block2: UInt64
    /// Channel+Source block, bits 192–255.
    public var block3: UInt64

    /// Creates a fingerprint from its four 64-bit blocks.
    public init(block0: UInt64, block1: UInt64,
                block2: UInt64, block3: UInt64) {
        self.block0 = block0
        self.block1 = block1
        self.block2 = block2
        self.block3 = block3
    }

    /// The all-zeros fingerprint. Used as the OR-reduce identity
    /// and as the null fingerprint for absent blocks.
    public static let zero = Fingerprint256(
        block0: 0, block1: 0, block2: 0, block3: 0)

    /// The four blocks as a 4-element array, for callers that prefer
    /// indexed access. The canonical access pattern is `block0`..`block3`.
    public var words: [UInt64] {
        get { [block0, block1, block2, block3] }
        set {
            precondition(newValue.count == 4, "words must have exactly 4 elements")
            self.block0 = newValue[0]
            self.block1 = newValue[1]
            self.block2 = newValue[2]
            self.block3 = newValue[3]
        }
    }

    /// Bitwise OR with another fingerprint — set-union semantics.
    @inlinable
    public func union(_ other: Fingerprint256) -> Fingerprint256 {
        return self.zip4(other, |)
    }
}

// MARK: - Test vectors (cookbook conformance § 18.2)
//
// Illustrative examples, not the canonical conformance vectors.
//
// Fingerprint256(block0: 0, block1: 0, block2: 0, block3: 0).wireBytes → all zero
// Fingerprint256(block0: 1, block1: 0, block2: 0, block3: 0).bit(at: 0) → true
// Fingerprint256(block0: 0, block1: 1, block2: 0, block3: 0).bit(at: 64) → true
// Hamming.distance(_:_:) over two fingerprints — see Hamming.swift
