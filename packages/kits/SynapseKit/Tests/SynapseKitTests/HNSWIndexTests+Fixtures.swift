// HNSWIndexTests+Fixtures.swift
//
// The RNG, vectors and brute-force reference of HNSWIndexTests (HNSWIndexTests.swift).

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension HNSWIndexTests {
    // MARK: - Helpers

    /// SplitMix64 state (identical algorithm to HNSWIndex.nextRandom and GauntletRNG).
    struct SplitMix64 {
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
            let f = Float(bits) / Float(UInt32.max)   // [0, 1]
            return f * 2.0 - 1.0                       // [-1, 1]
        }
    }

    /// Build a random `dim`-dimensional unit-norm float vector using the given RNG.
    func randomVector(dim: Int, rng: inout SplitMix64) -> [Float] {
        var v = (0..<dim).map { _ in rng.nextFloat() }
        let norm = v.reduce(Float(0)) { $0 + $1 * $1 }.squareRoot()
        guard norm > 0 else { return v }
        for i in v.indices { v[i] /= norm }
        return v
    }
}

/// Cosine distance between two equal-length float vectors.
private func cosineDistance(_ a: [Float], _ b: [Float]) -> Float {
    var dot: Float = 0, na: Float = 0, nb: Float = 0
    for i in 0..<a.count {
        dot += a[i] * b[i]
        na  += a[i] * a[i]
        nb  += b[i] * b[i]
    }
    let denom = na.squareRoot() * nb.squareRoot()
    guard denom > 0 else { return 1.0 }
    let sim = max(-1.0, min(1.0, dot / denom))
    return 1.0 - sim
}

/// Exact brute-force top-k by cosine distance (oracle for recall quality tests).
func bruteForceNearest(
    probe: [Float],
    corpus: [(itemID: String, vector: [Float])],
    k: Int
) -> Set<String> {
    let ranked = corpus
        .map { (id: $0.itemID, dist: cosineDistance(probe, $0.vector)) }
        .sorted { $0.dist < $1.dist }
    return Set(ranked.prefix(k).map(\.id))
}
