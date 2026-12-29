// HyperplaneFamily+BlockFamilies.swift

import Foundation

// MARK: - Estate seed ownership
//
// This file does not know which estate it serves. The base seed is
// supplied by the caller, and the families are a pure function of it
// and of the density the caller passes to blockFamilies (the block
// widths are fixed). LocusKit derives each estate's base seed from the
// uppercase, hyphenated estate UUID and passes it to blockFamilies, so
// the same UUID rebuilds the same four families in memory with density
// 1.0, the value LocusKit passes (LOCUSKIT_SPEC B-7c). The families
// are not stored in the estate manifest. The derivation uses no user
// entropy and no secure PRNG.
//
// In memory, the block 0 planes span 192 input bits and the block 1
// to 3 planes span 64. A `Hyperplane` holds positive and negative
// masks.
//
// Federation extends with H_shared_household, H_shared_fleet,
// H_shared_company, H_shared_industry, H_shared_msp — same
// generation, different seeds per pairing scope.

// MARK: - Canonical block-family generation
//
// One routine builds the four-block family set, for the estate-local
// families and the shared pairing families alike, so the two cannot
// drift apart. Each block's seed is diversified from the base seed,
// because `generate` does not vary its output on `blockIndex` and a
// shared seed would collapse the four blocks into one projection.
// Input widths are per block (block 0 is the 192-bit bitmap triple,
// blocks 1 through 3 are 64-bit facet words; cookbook section 3).

public extension HyperplaneFamily {

    /// Canonical per-block SimHash input widths (cookbook section 3).
    static let canonicalBlockWidths: [Int] = [192, 64, 64, 64]

    /// Generate the canonical four-block family set from one 32-byte
    /// base seed, `baseSeed`, which the caller supplies. LocusKit
    /// passes a base derived from the estate UUID; the shared pairing
    /// families pass their own. `baseSeed` is not the seed given to
    /// `generate`: each block's seed is diversified from it, so the
    /// four families use different seeds, and each block uses its
    /// canonical input width.
    static func blockFamilies(baseSeed: [UInt8], density: Double = 1.0) -> [HyperplaneFamily] {
        precondition(baseSeed.count == 32, "base seed must be 32 bytes")
        return (0..<4).map { block in
            HyperplaneFamily.generate(
                seed: diversifiedSeed(base: baseSeed, blockIndex: block),
                blockIndex: block,
                inputBitLength: canonicalBlockWidths[block],
                density: density)
        }
    }

    /// Mix a block index into a 32-byte base seed and expand the result
    /// back to 32 bytes. The base is reduced to one 64-bit FNV-1a digest
    /// before expansion, so the diversified seed carries at most 64 bits
    /// of the base seed's entropy. FNV-1a is not a cryptographic hash.
    /// Deterministic for a given base seed and block index.
    static func diversifiedSeed(base: [UInt8], blockIndex: Int) -> [UInt8] {
        var h: UInt64 = 0xCBF2_9CE4_8422_2325
        for byte in base {
            h ^= UInt64(byte)
            h = h &* 0x0000_0100_0000_01B3
        }
        h ^= UInt64(UInt8(truncatingIfNeeded: blockIndex))
        h = h &* 0x0000_0100_0000_01B3
        return expandSeed64(h)
    }

    /// Expand a 64-bit seed to 32 bytes via four SplitMix64 rounds.
    static func expandSeed64(_ seed: UInt64) -> [UInt8] {
        var out = [UInt8]()
        out.reserveCapacity(32)
        var s = seed
        for _ in 0..<4 {
            s = s &+ 0x9E37_79B9_7F4A_7C15
            var z = s
            z = (z ^ (z >> 30)) &* 0xBF58_476D_1CE4_E5B9
            z = (z ^ (z >> 27)) &* 0x94D0_49BB_1331_11EB
            z ^= z >> 31
            for j in 0..<8 {
                out.append(UInt8((z >> (j * 8)) & 0xFF))
            }
        }
        return out
    }
}
