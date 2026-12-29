// HNSWBuildTests+Fixtures.swift
//
// Distance and recall helpers of the HNSWBuildTests bulk-build cases
// (HNSWBuildTests+BulkBuild.swift).

import Testing
import Foundation
@testable import SynapseKit

// MARK: - Stored norm: distance bit-identity

/// Reference formula: one pass that recomputes BOTH norms on every call. This
/// is the cosine distance the index computed before norms were stored; the
/// stored-norm path must reproduce its bits exactly.
func recomputedCosineDistance(_ a: [Float], _ b: [Float]) -> Float {
    var dot: Float = 0, normA: Float = 0, normB: Float = 0
    for i in 0..<a.count {
        dot   += a[i] * b[i]
        normA += a[i] * a[i]
        normB += b[i] * b[i]
    }
    let denom = normA.squareRoot() * normB.squareRoot()
    guard denom > 0 else { return 1.0 }
    return 1.0 - Swift.max(-1.0, Swift.min(1.0, dot / denom))
}

/// recall@k of `idx` over `probes` against their precomputed brute-force top-k.
func recallAtK(_ idx: HNSWIndex, probes: [[Float]], truth: [[Int]], k: Int) async throws -> Double {
    var hits = 0
    for (probeIndex, p) in probes.enumerated() {
        let got = Set(try await idx.search(probe: p, modelID: "m", k: k).map { Int($0.itemID.dropFirst(5))! })
        hits += truth[probeIndex].filter { got.contains($0) }.count
    }
    return Double(hits) / Double(probes.count * k)
}
