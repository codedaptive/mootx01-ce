// MIHBruteForceBulkBuildConformanceTests.swift
//
// MIHIndex bulk build == BruteForceIndex. MIH fixtures: SynapseKitTestSupport+IndexMIH.swift and SynapseKitTestSupport+IndexKeys.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

// MARK: - Suite: bulk build conformance (MIH == BruteForce via build(from:))

/// Both MIHIndex and BruteForceIndex, built via the bulk `build(from:)`
/// path from the same ResidentVectorArray, must produce identical
/// `findNearest` output (k=10, ~500 fuzz vectors, fixed seed).
///
/// This gates the exactness of the `build(from:)` code path specifically
/// (distinct from the `add()` path used in the canonical vector tests).
@Suite("MIH-BruteForce bulk-build conformance (W8b)", .serialized, .scratchDirectory)
struct MIHBruteForceBulkBuildConformanceTests {
    /// Bulk-build from a 500-vector fuzz array, seed 0x1234ABCD.
    ///
    /// Builds both MIHIndex (m=16) and BruteForceIndex from the same
    /// ResidentVectorArray via `build(from:)`. Runs 25 random probes
    /// (same seed, shifted). Asserts bit-for-bit identical output (same
    /// hits, same order, same distances, same itemIDs) on every probe.
    ///
    /// The 500-vector corpus with 25 probes runs at the same seed on both
    /// the fixed corpus and varied probes, making the test deterministic
    /// and reproducible across platforms.
    // slow: 500 eager sidecar appends, two bulk-built indexes and 25 random
    // m=16, k=10 probes with the default 2^20 flip-mask budget per search.
    // Keep the bulk fixture and all 25 exactness cases; fewer rows do not
    // reduce that per-probe budget. ~29.9 s alone
    // (serial run, 2026-11-05, debug build).
    @Test func bulkBuild_500vectors_25probes_mih16_equalsbruteforce() async throws {
        let n = 500
        let k = 10
        let seed: UInt64 = 0x1234_ABCD_5678_EF01

        // Build the fuzz corpus with a deterministic sequence.
        let corpus = randomPayloads(count: n, seed: seed)
        let bruteForce = BruteForceIndex()
        let mih = MIHIndex(bandCount: .m16)

        // Build both indexes from the same ResidentVectorArray (the bulk path).
        // First assemble the array via ResidentArrayStore, then snapshot it.
        let url = scratchURL("w8b-bulk", "vec")

        let store = ResidentArrayStore(sidecarURL: url)
        for r in corpus {
            try await store.append(key: r.key, bytes: r.payload.bytes)
        }
        let arr = await store.snapshot()

        // Build both indexes via the bulk build(from:) path.
        await bruteForce.build(from: arr)
        await mih.build(from: arr)

        // Generate 25 random probes from the same seed (phase-shifted).
        var probeState: UInt64 = seed ^ 0xDEAD_BEEF_CAFE_0000
        // 25 probes, not n: each random k=10 probe costs ~300k flip-mask
        // enumerations at m=16 in debug builds; 500 probes blows the 3-minute
        // test budget while adding no conformance value beyond ~25.
        for i in 0..<25 {
            let pb0 = xorshift64(&probeState)
            let pb1 = xorshift64(&probeState)
            let pb2 = xorshift64(&probeState)
            let pb3 = xorshift64(&probeState)
            let probe = VectorPayload(engram: Engram(blocks: pb0, pb1, pb2, pb3))

            let bruteHits = try await bruteForce.search(
                probe: probe, metric: .hamming, k: k, filter: nil)
            let mihHits = try await mih.search(
                probe: probe, metric: .hamming, k: k, filter: nil)

            assertHitsIdentical(mihHits, bruteHits,
                                context: "W8b probe[\(i)] n=\(n) k=\(k)")
        }
    }

    /// Bulk-build with all four m values {4,8,16,32}.
    ///
    /// Same corpus (200 vectors, seed 0xFEED_BABE), 50 probes per m value.
    /// Each MIH must produce identical output to BruteForce. This confirms
    /// the `build(from:)` path is correct for all conformance-gated m values.
    ///
    /// PROBE DESIGN — near-duplicate probes with k=1, NOT random probes with
    /// k=10: MIH's progressive-radius search terminates once (radius+1)·m
    /// exceeds the k-th best distance. A random probe over random data has a
    /// k-th best of ~120 bits, which at m=4 (64-bit bands) demands radius ~29
    /// — C(64,29) ≈ 1.4×10^18 flip masks per band, combinatorially infeasible
    /// (this shape is intractable). Probing with
    /// a STORED vector ±≤2 flipped bits plants the best hit at distance ≤2,
    /// so every m terminates at radius ≤2 while still proving the bulk-built
    /// index put every live slot in the right buckets: a mis-indexed slot
    /// makes MIH miss the planted neighbour and diverge from brute force.
    /// Deep-k conformance on random data lives in the test above (m=16, where
    /// the enumeration is tractable).
    // slow: 200 vectors and 50 asserted probes for every band count; ~0.9 s alone (serial runs, 2026-11-05, debug build).
    @Test func bulkBuild_200vectors_allMValues_equalsbruteforce() async throws {
        let n = 200
        let seed: UInt64 = 0xFEED_BABE_1234_5678

        let corpus = randomPayloads(count: n, seed: seed)
        let url = scratchURL("w8b-m-values", "vec")

        // Only the in-memory snapshot is read; avoid a sidecar rewrite per row.
        let store = ResidentArrayStore(sidecarURL: url)
        try await store.appendBatchDeferred(records: corpus.map { (key: $0.key, bytes: $0.payload.bytes) })
        let arr = await store.snapshot()

        let bruteForce = BruteForceIndex()
        await bruteForce.build(from: arr)

        // For each m value, build MIH from the same array and cross-check.
        for bandCount in MIHBandCount.allCases {
            let mih = MIHIndex(bandCount: bandCount)
            await mih.build(from: arr)

            for i in 0..<50 {
                // Probe = stored vector (i·7 mod n) with 0/1/2 deterministic
                // byte-level bit flips — the planted nearest neighbour that
                // every band count can reach at a tiny radius.
                var probeBytes = corpus[(i * 7) % n].payload.bytes
                for f in 0..<(i % 3) {
                    let bitIndex = (i * 13 + f * 97 + 7) % 256
                    probeBytes[bitIndex / 8] ^= UInt8(1) << UInt8(bitIndex % 8)
                }
                let probe = VectorPayload(kind: .binary, dim: 256, bytes: probeBytes)
                let bruteHits = try await bruteForce.search(
                    probe: probe, metric: .hamming, k: 1, filter: nil)
                let mihHits = try await mih.search(
                    probe: probe, metric: .hamming, k: 1, filter: nil)
                assertHitsIdentical(mihHits, bruteHits,
                                    context: "W8b m=\(bandCount.rawValue) probe[\(i)]")
            }
        }
    }
}
