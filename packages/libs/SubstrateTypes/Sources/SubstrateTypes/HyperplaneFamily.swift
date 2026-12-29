// HyperplaneFamily.swift
//
// 64 pseudo-random hyperplanes per fingerprint block, generated
// deterministically from a 32-byte seed the caller supplies. Four
// families total (H_0..H_3), one per block of the 256-bit
// fingerprint, each from a per-block seed that blockFamilies derives
// from the caller's base seed.
//
// Each hyperplane is a ±1-valued vector of the appropriate length
// (192 for block 0, 64 for blocks 1–3). For binary inputs, the
// dot product reduces to:
//
//   sign(<v, h>) = sign(popcount(v & h.positive) - popcount(v & h.negative))
//
// The hyperplane is stored as two bit-vector masks (`positiveMask`
// and `negativeMask`) covering its ±1 entries. Bits that are
// neither +1 nor −1 are zero in both masks. Dense ±1 planes are the
// default; lower density zeroes components. The cookbook leaves dense
// versus sparse both valid and unresolved (OQ-2.1).
//
// CONSTITUTIONAL: the base seed behind an estate's families must not
// change within that estate version. `generate` takes the seed from
// its caller. LocusKit derives an estate's base seed from the
// uppercase, hyphenated estate UUID, so the seed is fixed along with
// the estate (LOCUSKIT_SPEC B-7c). Rotation requires a new estate or
// a v2 successor architecture migration. This is what makes
// fingerprints stable across captures and what allows cross-replica
// sync (CRDT § 5) to converge.

import Foundation

/// A family of 64 hyperplanes covering one fingerprint block.
/// The family is an in-memory value and is not stored in the estate
/// manifest. For an estate, LocusKit builds it from the UUID-derived
/// base seed through `blockFamilies` (LOCUSKIT_SPEC B-7c).
public struct HyperplaneFamily: Sendable, Codable, Equatable {
    /// Fingerprint block this family projects. 0, 1, 2, or 3.
    public let blockIndex: Int          // 0, 1, 2, or 3
    /// Input width in bits. 192 for block 0, 64 for blocks 1–3.
    public let inputBitLength: Int      // 192 for block 0, 64 for blocks 1–3
    /// The 64 hyperplanes.
    public let planes: [Hyperplane]     // exactly 64 planes

    /// Creates a family. Traps unless `blockIndex` is 0...3, `planes` holds
    /// exactly 64 planes, and every plane has `inputBitLength` bits.
    public init(blockIndex: Int,
                inputBitLength: Int,
                planes: [Hyperplane]) {
        precondition((0..<4).contains(blockIndex),
                     "block index must be 0..3")
        precondition(planes.count == 64,
                     "hyperplane family requires exactly 64 planes")
        precondition(planes.allSatisfy { $0.bitLength == inputBitLength },
                     "all planes must share input bit length")
        self.blockIndex = blockIndex
        self.inputBitLength = inputBitLength
        self.planes = planes
    }

    private enum CodingKeys: String, CodingKey {
        case blockIndex, inputBitLength, planes
    }

    /// Decodes a stored family. Refuses a `blockIndex` outside 0...3, a
    /// negative `inputBitLength`, a plane count other than 64, or a plane
    /// whose `bitLength` differs from `inputBitLength` with
    /// `DecodingError.dataCorrupted` instead of trapping. Each plane is
    /// checked by `Hyperplane.init(from:)` as it decodes.
    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let blockIndex = try container.decode(Int.self, forKey: .blockIndex)
        guard (0..<4).contains(blockIndex) else {
            throw DecodingError.dataCorruptedError(
                forKey: .blockIndex, in: container,
                debugDescription: "blockIndex must be 0...3")
        }
        let inputBitLength = try container.decode(Int.self, forKey: .inputBitLength)
        guard inputBitLength >= 0 else {
            throw DecodingError.dataCorruptedError(
                forKey: .inputBitLength, in: container,
                debugDescription: "inputBitLength must not be negative")
        }
        let planes = try container.decode([Hyperplane].self, forKey: .planes)
        guard planes.count == 64 else {
            throw DecodingError.dataCorruptedError(
                forKey: .planes, in: container,
                debugDescription: "family requires exactly 64 planes")
        }
        guard planes.allSatisfy({ $0.bitLength == inputBitLength }) else {
            throw DecodingError.dataCorruptedError(
                forKey: .planes, in: container,
                debugDescription: "every plane's bitLength must equal inputBitLength")
        }
        self.blockIndex = blockIndex
        self.inputBitLength = inputBitLength
        self.planes = planes
    }
}
