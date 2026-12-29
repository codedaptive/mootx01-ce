// HNSWBuildBenchTests.swift
//
// HNSW rebuild benchmark. Skipped unless MOOTX01_HNSW_BENCH=1; run in release.
//
// Builds an index over N vectors (default 100,000 × 384, the
// publish-path shape) and reports build wall time plus recall@10 against an
// exact brute-force scan over 100 held-out probes.
//
// Run:
//   MOOTX01_HNSW_BENCH=1 HNSW_BENCH_MODE=sequential|bulk \
//   SWIFT_TEST_ARGS="-c release -Xswiftc -enable-testing --filter HNSWBuildBenchTests" \
//   make test-one DIR=packages/kits/SynapseKit
//
// `sequential` is the per-row insert loop; `bulk` is HNSWIndex.buildBulk with
// every active core. Optional env: HNSW_BENCH_N (corpus size),
// HNSW_BENCH_THREADS (bulk worker count).

import Testing
import Foundation
@testable import SynapseKit

@Suite("HNSW rebuild benchmark")
struct HNSWBuildBenchTests {

    private static let env = ProcessInfo.processInfo.environment

    /// Low-intrinsic-dimension corpus, the shape real embeddings have: each
    /// vector is a 24-dim latent point (uniform in [-1, 1]) projected to `dim`
    /// through a fixed random matrix, plus uniform noise at 0.05 amplitude,
    /// unit-normalised. The arithmetic order is fixed, so every run benchmarks
    /// the identical floats.
    private static func corpus(seed: UInt64, n: Int, dim: Int) -> [[Float]] {
        let latent = 24
        var rng = HNSWBuildRNG(state: seed)
        var proj: [[Float]] = []
        for _ in 0..<latent { proj.append((0..<dim).map { _ in rng.unit() }) }
        var out: [[Float]] = []
        out.reserveCapacity(n)
        for _ in 0..<n {
            let z = (0..<latent).map { _ in rng.unit() }
            var v = [Float](repeating: 0, count: dim)
            for (zi, row) in zip(z, proj) {
                for j in 0..<dim { v[j] += zi * row[j] }
            }
            for j in 0..<dim { v[j] += 0.05 * rng.unit() }
            var sq: Float = 0
            for x in v { sq += x * x }
            let norm = sq.squareRoot()
            for j in 0..<dim { v[j] /= norm }
            out.append(v)
        }
        return out
    }

    /// Exact top-k item indices by cosine similarity (vectors are unit length).
    private static func exactTopK(_ data: [[Float]], _ probe: [Float], _ k: Int) -> [Int] {
        var scored: [(Float, Int)] = []
        scored.reserveCapacity(data.count)
        for (i, v) in data.enumerated() {
            var dot: Float = 0
            for j in 0..<probe.count { dot += v[j] * probe[j] }
            scored.append((dot, i))
        }
        scored.sort { $0.0 != $1.0 ? $0.0 > $1.0 : $0.1 < $1.1 }
        return scored.prefix(k).map { $0.1 }
    }

    @Test(.enabled(if: env["MOOTX01_HNSW_BENCH"] == "1"))
    func hnswRebuildBench() async throws {
        let n = Int(Self.env["HNSW_BENCH_N"] ?? "") ?? 100_000
        let mode = Self.env["HNSW_BENCH_MODE"] ?? "sequential"
        let dim = 384, q = 100, k = 10

        let all = Self.corpus(seed: 0xBE7C4, n: n + q, dim: dim)
        let data = Array(all[0..<n]), probes = Array(all[n...])

        let clock = ContinuousClock()
        let idx = HNSWIndex()
        let t0 = clock.now
        switch mode {
        case "sequential":
            for (i, v) in data.enumerated() {
                await idx.insert(itemID: String(i), modelID: "m", vector: v)
            }
        case "bulk":
            let threads = Int(Self.env["HNSW_BENCH_THREADS"] ?? "") ?? hnswDefaultBuildThreads()
            print("HNSW_BENCH bulk threads=\(threads)")
            let items = data.enumerated().map { (itemID: String($0.offset), modelID: "m", vector: $0.element) }
            await idx.buildBulk(items, threads: threads)
        default:
            Issue.record("unknown HNSW_BENCH_MODE \(mode)")
            return
        }
        let build = clock.now - t0

        var hits = 0
        for p in probes {
            let truth = Self.exactTopK(data, p, k)
            let got = Set(try await idx.search(probe: p, modelID: "m", k: k).map { Int($0.itemID)! })
            hits += truth.filter { got.contains($0) }.count
        }
        let recall = Double(hits) / Double(q * k)
        let buildS = Double(build.components.seconds) + Double(build.components.attoseconds) / 1e18
        print(String(format: "HNSW_BENCH swift mode=%@ n=%d dim=%d build_s=%.2f recall@10=%.4f",
                     mode, n, dim, buildS, recall))
    }
}
