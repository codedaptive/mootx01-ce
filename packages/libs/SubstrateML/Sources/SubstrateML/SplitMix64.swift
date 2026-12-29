// SplitMix64.swift
//
// Part of random walks with restart; the overview is in RandomWalks.swift.

import Foundation
import SubstrateTypes

// MARK: - SplitMix64 (mirror of harness/SplitMix64.swift)

public struct SplitMix64 {
    public var state: UInt64
    public init(seed: UInt64) { self.state = seed }
    public mutating func next() -> UInt64 {
        state = state &+ 0x9E3779B97F4A7C15
        var z = state
        z = (z ^ (z >> 30)) &* 0xBF58476D1CE4E5B9
        z = (z ^ (z >> 27)) &* 0x94D049BB133111EB
        return z ^ (z >> 31)
    }
}
