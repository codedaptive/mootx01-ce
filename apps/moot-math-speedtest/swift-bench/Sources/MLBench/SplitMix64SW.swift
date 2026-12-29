// MLBench/SplitMix64SW.swift
//
// The ml-bench input PRNG.

// SplitMix64 PRNG. Fixed constants so a given seed reproduces the same stream.
struct SplitMix64SW {
    var state: UInt64
    init(seed: UInt64) { self.state = seed }
    mutating func next() -> UInt64 {
        state = state &+ 0x9E3779B97F4A7C15
        var z = state
        z = (z ^ (z >> 30)) &* 0xBF58476D1CE4E5B9
        z = (z ^ (z >> 27)) &* 0x94D049BB133111EB
        return z ^ (z >> 31)
    }
    mutating func nextF32() -> Float32 { Float32(next() >> 32) / Float32(UInt32.max) }
    mutating func nextF64() -> Double  { Double(next()) / Double(UInt64.max) }
}
