// HNSWBulkBuildTests+Fixtures.swift
//
// The integration copy of the HNSWBulkBuildTests helpers. `bulkDigests` lives
// here only. `HNSWBuildRNG`, `hnswBuildCorpus`, `hnswGraphDigest` and
// `hnswSearchDigest` are byte-identical copies of the unit originals in
// Tests/SynapseKitTests/SynapseKitTestSupport+IndexHNSWBuild.swift: a test
// target cannot import another test target. The two copies must stay
// identical or the goldens stop matching.

import Testing
import Foundation
@testable import SynapseKit

/// Bulk-build digests (graph, search) for rows + probes at a thread count.
func bulkDigests(_ rows: [[Float]], _ probes: [[Float]], threads: Int) async throws -> (UInt64, UInt64) {
    let items = rows.enumerated().map {
        (itemID: String(format: "item-%05d", $0.offset), modelID: "m", vector: $0.element)
    }
    let idx = HNSWIndex()
    await idx.buildBulk(items, threads: threads)
    return (hnswGraphDigest(await idx.graphRows()), try await hnswSearchDigest(idx, probes: probes, k: 10))
}

/// SplitMix64, the same generator the index uses for levels.
struct HNSWBuildRNG {
    var state: UInt64
    mutating func next() -> UInt64 {
        state &+= 0x9e3779b97f4a7c15
        var z = state
        z = (z ^ (z >> 30)) &* 0xbf58476d1ce4e5b9
        z = (z ^ (z >> 27)) &* 0x94d049bb133111eb
        return z ^ (z >> 31)
    }
    /// Uniform Float in [-1, 1) from the top 24 bits.
    mutating func unit() -> Float {
        Float(next() >> 40) / Float(1 << 24) * 2.0 - 1.0
    }
}

/// Deterministic clustered corpus: `n` vectors of `dim` floats, each a random
/// cluster centre plus uniform noise, unit-normalised. Clustered rather than
/// uniform because real embeddings are clustered.
func hnswBuildCorpus(seed: UInt64, n: Int, dim: Int, clusters: Int) -> [[Float]] {
    var rng = HNSWBuildRNG(state: seed)
    var centres: [[Float]] = []
    for _ in 0..<clusters { centres.append((0..<dim).map { _ in rng.unit() }) }
    var out: [[Float]] = []
    out.reserveCapacity(n)
    for _ in 0..<n {
        let c = centres[Int(rng.next() % UInt64(clusters))]
        var v = [Float](repeating: 0, count: dim)
        for j in 0..<dim { v[j] = c[j] + 0.6 * rng.unit() }
        var sq: Float = 0
        for x in v { sq += x * x }
        let norm = sq.squareRoot()
        if norm > 0 { for j in 0..<dim { v[j] /= norm } }
        out.append(v)
    }
    return out
}

/// FNV-1a 64 folded over every field of the serialised graph rows.
func hnswGraphDigest(_ rows: [HNSWIndex.GraphRow]) -> UInt64 {
    var h: UInt64 = 0xcbf29ce484222325
    func eat<S: Sequence>(_ bytes: S) where S.Element == UInt8 {
        for b in bytes { h ^= UInt64(b); h = h &* 0x100000001b3 }
    }
    for r in rows {
        withUnsafeBytes(of: r.nodeIdx.littleEndian) { eat($0) }
        eat(Array(r.nodeID.utf8))
        withUnsafeBytes(of: UInt64(r.layer).littleEndian) { eat($0) }
        eat(r.neighboursBlob)
    }
    return h
}

/// FNV-1a 64 over the (itemID, distance) sequence of k-NN searches.
func hnswSearchDigest(_ idx: HNSWIndex, probes: [[Float]], k: Int) async throws -> UInt64 {
    var h: UInt64 = 0xcbf29ce484222325
    for p in probes {
        for m in try await idx.search(probe: p, modelID: "m", k: k) {
            var bytes = Array(m.itemID.utf8)
            withUnsafeBytes(of: Int32(m.distance).littleEndian) { bytes.append(contentsOf: $0) }
            for b in bytes { h ^= UInt64(b); h = h &* 0x100000001b3 }
        }
    }
    return h
}
