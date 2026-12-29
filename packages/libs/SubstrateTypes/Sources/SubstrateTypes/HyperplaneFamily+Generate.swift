// HyperplaneFamily+Generate.swift

import Foundation

extension HyperplaneFamily {
    /// Deterministic generation from a 32-byte seed. The caller
    /// supplies the seed; this function neither chooses nor stores
    /// it. Two calls with the same seed, inputBitLength and density
    /// produce identical planes. The families then differ only if their
    /// stored blockIndex differs, which does not change the planes.
    /// Distinct seeds can produce
    /// identical planes: the seed folds into one 64-bit PRNG state,
    /// and that fold is symmetric in the last three 8-byte words, so
    /// seeds that differ only by permuting those words give the same
    /// state. Estates reach this through `blockFamilies`, which gives
    /// each block its own diversified seed (LOCUSKIT_SPEC B-7c).
    ///
    /// `blockIndex` is stored in the result but does not change the planes.
    /// Use `blockFamilies(baseSeed:density:)` for four distinct blocks.
    ///
    /// `density` controls the proportion of non-zero entries in
    /// each plane. 1.0 (the default) means dense ±1; 0.5 means roughly
    /// half the bits are 0. The cookbook (OQ-2.1) leaves dense and
    /// sparse planes both valid and unresolved.
    public static func generate(seed: [UInt8],
                                blockIndex: Int,
                                inputBitLength: Int,
                                density: Double = 1.0) -> HyperplaneFamily {
        precondition(seed.count == 32, "seed must be 32 bytes")
        precondition(density > 0 && density <= 1.0,
                     "density must be in (0, 1]")
        var rng = HyperplanePRNG(seed: seed)
        let wordCount = (inputBitLength + 63) / 64
        var planes = [Hyperplane]()
        planes.reserveCapacity(64)
        for _ in 0..<64 {
            var pos = [UInt64](repeating: 0, count: wordCount)
            var neg = [UInt64](repeating: 0, count: wordCount)
            for bit in 0..<inputBitLength {
                let r = rng.next()
                // Compute activeThreshold safely. At density = 1.0,
                // Double(UInt64.max) rounds up past UInt64.max and
                // UInt64(...) would trap; treat density >= 1.0 as
                // "every bit active" without going through the
                // floating-point round-trip.
                let isActive: Bool
                if density >= 1.0 {
                    isActive = true
                } else {
                    let activeThreshold = UInt64(Double(UInt64.max) * density)
                    isActive = r < activeThreshold
                }
                if isActive {
                    // Active bit: choose +1 or -1 by another draw
                    let signDraw = rng.next()
                    if signDraw & 1 == 1 {
                        pos[bit / 64] |= (UInt64(1) << (bit % 64))
                    } else {
                        neg[bit / 64] |= (UInt64(1) << (bit % 64))
                    }
                }
            }
            planes.append(Hyperplane(positiveMask: pos,
                                     negativeMask: neg,
                                     bitLength: inputBitLength))
        }
        return HyperplaneFamily(blockIndex: blockIndex,
                                 inputBitLength: inputBitLength,
                                 planes: planes)
    }
}

// MARK: - HyperplanePRNG
//
// Deterministic, fast, well-mixed PRNG suitable for generating
// hyperplane bit patterns from a 32-byte seed. Not cryptographic;
// fine here because the planes are not treated as secret. They are
// a deterministic function of the caller's seed, the input bit length
// and the density passed to generate, and nothing in this file keeps
// that seed private. What matters is determinism and good statistical
// distribution.

/// SplitMix64-style generator. Private to this file.
private struct HyperplanePRNG {
    private var state: UInt64

    /// Folds the 32-byte seed into one 64-bit state.
    init(seed: [UInt8]) {
        precondition(seed.count == 32, "seed must be 32 bytes")
        var s: UInt64 = 0
        for i in 0..<8 {
            s |= UInt64(seed[i]) << (i * 8)
        }
        // Mix in the next 24 bytes so all seed bits influence state.
        for chunk in 1..<4 {
            var w: UInt64 = 0
            for i in 0..<8 {
                w |= UInt64(seed[chunk * 8 + i]) << (i * 8)
            }
            s ^= w &+ 0x9E3779B97F4A7C15
        }
        self.state = s
    }

    /// Advances the state and returns the next mixed 64-bit output.
    mutating func next() -> UInt64 {
        state = state &+ 0x9E3779B97F4A7C15
        var z = state
        z = (z ^ (z >> 30)) &* 0xBF58476D1CE4E5B9
        z = (z ^ (z >> 27)) &* 0x94D049BB133111EB
        return z ^ (z >> 31)
    }
}
