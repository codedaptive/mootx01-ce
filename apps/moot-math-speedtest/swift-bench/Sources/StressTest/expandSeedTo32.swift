// StressTest/expandSeedTo32.swift
//
// The 32 seed bytes the simhash cells give HyperplaneFamily.

// HyperplaneFamily needs 32 seed bytes, while the bench RNG yields a u64.
// Four SplitMix64 rounds use the same increment and mixing constants as the
// substrate's SimHash PRNG; both ports encode the words little-endian to give
// the family generator the same seed bytes.
func expandSeedTo32(_ seed: UInt64) -> [UInt8] {
    var out = [UInt8](repeating: 0, count: 32)
    var s = seed
    for i in 0..<4 {
        s = s &+ 0x9E3779B97F4A7C15
        var z = s
        z = (z ^ (z >> 30)) &* 0xBF58476D1CE4E5B9
        z = (z ^ (z >> 27)) &* 0x94D049BB133111EB
        z ^= z >> 31
        for j in 0..<8 {
            out[i * 8 + j] = UInt8((z >> (j * 8)) & 0xFF)
        }
    }
    return out
}
