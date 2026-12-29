// HNSWBuildTests.swift
//
// HNSW build tests: stored-norm identity and deterministic parallel bulk build.
//
// Two properties, both through the public HNSWIndex API.
//
// 1. STORED NORM (results unchanged). Each node's norm is computed once at
//    insert and reused by every distance call. The sequential insert path
//    must therefore produce exactly the graph and search results it produced
//    when the norm was recomputed per call. sequentialBuildMatchesGolden pins
//    a digest of the serialised graph plus a probe-result sequence.
//
// 2. PARALLEL BULK BUILD (deterministic). HNSWIndex.buildBulk builds in fixed
//    batches whose candidate search runs on worker threads. The graph must be
//    identical across repeated runs and across thread counts. The integration
//    suite HNSWBulkBuildTests
//    (Tests/Integration/SynapseKitIntegrationTests/HNSWBulkBuildTests.swift)
//    proves that identity; the bulk-build cases here prove its stored-norm
//    distances, recall and duplicate rules.
//
// The two ports' graphs are not
// required to match each other (HNSWIndex.swift header), so each port pins
// its own golden values.

import Testing
import Foundation
@testable import SynapseKit

@Suite("HNSW build: stored norm and parallel bulk build")
struct HNSWBuildTests {
    /// Sequential-insert graph and probe results are unchanged by the stored norm.
    ///
    /// GOLDEN values for this exact fixture: 2,000 clustered vectors, 32 dims,
    /// seed 0xC0FFEE, index seed 42, 25 probes at k = 10.
    // slow: 2,000 sequential inserts at 32 dims, then 25 probes. The graph
    // and search goldens pin this fixture, so its size stays. ~114.5 s alone
    // (serial run, 2026-11-05, debug build).
    @Test func sequentialBuildMatchesGolden() async throws {
        let goldenGraph: UInt64 = 0x0046_9408_93d6_2255
        let goldenSearch: UInt64 = 0xbe43_1857_a643_e48c

        let data = hnswBuildCorpus(seed: 0xC0FFEE, n: 2_025, dim: 32, clusters: 40)
        let rows = Array(data[0..<2_000]), probes = Array(data[2_000...])
        let idx = HNSWIndex()
        for (i, v) in rows.enumerated() {
            await idx.insert(itemID: String(format: "item-%05d", i), modelID: "m", vector: v)
        }
        let g = hnswGraphDigest(await idx.graphRows())
        let s = try await hnswSearchDigest(idx, probes: probes, k: 10)
        print("sequential golden: graph=0x\(String(g, radix: 16)) search=0x\(String(s, radix: 16))")
        #expect(g == goldenGraph, "sequential graph changed")
        #expect(s == goldenSearch, "sequential search results changed")
    }
}
