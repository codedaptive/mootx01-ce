// HNSWBulkBuildTests.swift
//
// HNSWIndex bulk build gives identical graph and search digests across runs
// and thread counts. It is in the integration group because ten 3,000-row
// bulk builds take minutes. The helpers: HNSWBulkBuildTests+Fixtures.swift.

import Testing
import Foundation
@testable import SynapseKit

@Suite("HNSW bulk build: identical across runs and thread counts")
struct HNSWBulkBuildTests {
    /// Each bulk build matches the pinned graph and search digests across two
    /// runs at each thread count (1 runs inline).
    ///
    /// 3,000 rows span 12 batches of hnswBuildBatch = 256, so frozen-graph
    /// search, in-batch exact candidates, entry-point promotion inside a batch
    /// and back-edge shrinks across batches are all exercised. GOLDEN values
    /// pin the bulk graph and search results for this fixture.
    @Test func bulkBuildIsIdenticalAcrossRunsAndThreadCounts() async throws {
        // slow: ten bulk builds of 3,000 rows (threads 1, 2, 3, 8 and 17,
        // twice each). The graph and search goldens pin the size; fewer builds
        // would drop a thread count or repeat-run case. ~400 s in a full test
        // run at load 88 (2026-11-08, debug build).
        let goldenGraph: UInt64 = 0x7798_dde1_32ba_0621
        let goldenSearch: UInt64 = 0x3e3a_2f8c_1e49_c635

        let data = hnswBuildCorpus(seed: 0xB01C, n: 3_025, dim: 32, clusters: 40)
        let rows = Array(data[0..<3_000]), probes = Array(data[3_000...])
        for threads in [1, 2, 3, 8, 17] {
            for run in 0..<2 {
                let (graph, search) = try await bulkDigests(rows, probes, threads: threads)
                print("bulk golden: graph=0x\(String(graph, radix: 16)) search=0x\(String(search, radix: 16)) threads=\(threads) run=\(run)")
                #expect(graph == goldenGraph, "bulk graph changed at threads=\(threads) run=\(run)")
                #expect(search == goldenSearch, "bulk search results changed at threads=\(threads) run=\(run)")
            }
        }
    }
}
