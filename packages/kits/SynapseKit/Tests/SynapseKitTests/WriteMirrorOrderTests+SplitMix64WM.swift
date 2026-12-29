// WriteMirrorOrderTests+SplitMix64WM.swift
//
// The RNG of WriteMirrorOrderTests (WriteMirrorOrderTests+Fixtures.swift).

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

// MARK: - SplitMix64WM (local copy to avoid cross-suite symbol collision)

/// SplitMix64 RNG for reproducible vector generation (same algorithm as the
/// HNSW suites), named for this suite.
struct SplitMix64WM {
    var state: UInt64

    mutating func next() -> UInt64 {
        state &+= 0x9e3779b97f4a7c15
        var z = state
        z = (z ^ (z >> 30)) &* 0xbf58476d1ce4e5b9
        z = (z ^ (z >> 27)) &* 0x94d049bb133111eb
        return z ^ (z >> 31)
    }

    /// Uniform Float in [-1, 1].
    mutating func nextFloat() -> Float {
        let bits = UInt32(truncatingIfNeeded: next() >> 33)
        let f = Float(bits) / Float(UInt32.max)
        return f * 2.0 - 1.0
    }
}
