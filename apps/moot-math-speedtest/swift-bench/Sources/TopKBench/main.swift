// TopKBench/main.swift
//
// Branchless top-K ladder maintenance
// (cookbook §17.6). Sweeps K and N independently to characterize
// the SimdKernel.hammingTopK vs ScalarKernel.hammingTopK
// crossover and check the cookbook §17.1 hot-path budget of
// K=10 over 1M rows < 100 µs.
//
// USAGE
//
//   topk-bench [--seed <0xhex>]
//              [--metric <name>]    (hamming | jaccard; default: hamming)
//              [--kernel <name>]    (default: scalar then simd, neon and
//                                     metal only when named; hamming only)
//              [--n <list>]          (default: 256,1024,4096,16384,65536,262144,1048576)
//              [--k <list>]          (default: 1,4,10,32,100)
//              [--out <path>]
//              [--quick]
//
// METRIC jaccard (cookbook §8.21): benches the
// production SubstrateTypes.Jaccard similarity in a brute-force
// top-K scan. There is no kernel Jaccard op — the product serves
// BinaryMetric.jaccard from the brute-force engine only (MIH is
// Hamming-specific) — so the jaccard variant runs one scalar
// brute-force scan per (N, K) cell and reports kernel "scalar". Output op "jaccard_top_k",
// default file jaccard_topk-swift.json; same measurement fields as
// hamming_top_k so hamming-vs-jaccard scan cost is a field diff.
//
// OUTPUT
//
//   Structured JSON with per-(kernel, N, K) latency, written to
//   apps/moot-math-speedtest/results/{date}-{hw}/ (tracked),
//   as computed by defaultOutputDir() (unless --out names
//   the file).
//
// FILE LAYOUT
//
//   Each type and helper sits in its own file in this folder. This file
//   holds the top-level code, the constants it reads, and defaultOutputDir,
//   which passes this file's #filePath to BenchPaths.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference
import SubstrateTypes

let DEFAULT_SEED: UInt64 = 0xCAFEBABEDEADBEEF
let DEFAULT_N: [Int] = [256, 1024, 4096, 16384, 65536, 262144, 1048576]
let DEFAULT_K: [Int] = [1, 4, 10, 32, 100]

let WARMUP_FULL_NS: UInt64 = 50_000_000
let MEASURE_FULL_NS: UInt64 = 200_000_000
let WARMUP_QUICK_NS: UInt64 = 10_000_000
let MEASURE_QUICK_NS: UInt64 = 40_000_000

/// Default output folder: apps/moot-math-speedtest/results/{date}-{hw}/.
/// BenchPaths owns the path arithmetic (and its test); this file must stay
/// directly in swift-bench/Sources/TopKBench/ for the four-component walk.
func defaultOutputDir() -> String {
    defaultResultsDir(sourceFile: #filePath, date: todayDate(), hardwareTag: Hardware.tag())
}

// ----- main -----

let args = parseArgs()

// A named --kernel is measured alone; with no --kernel, the default sweep,
// scalar then simd (BenchPaths).
let kernels: [KernelKind]
if let k = args.kernel {
    kernels = [k]
} else {
    kernels = defaultSweepKernels()
}

let (warmupNS, measureNS): (UInt64, UInt64) = args.quick
    ? (WARMUP_QUICK_NS, MEASURE_QUICK_NS)
    : (WARMUP_FULL_NS, MEASURE_FULL_NS)

let outPath: String
if let p = args.out {
    outPath = p
} else {
    let dir = defaultOutputDir()
    try? FileManager.default.createDirectory(atPath: dir, withIntermediateDirectories: true)
    outPath = args.metric == "jaccard"
        ? "\(dir)/jaccard_topk-swift.json"
        : "\(dir)/hamming_topk-swift.json"
}

let err = FileHandle.standardError
err.write("# topk-bench (swift)\n".data(using: .utf8)!)
err.write(String(format: "# seed:       0x%016llx\n", args.seed).data(using: .utf8)!)
err.write("# hardware:   \(Hardware.tag())\n".data(using: .utf8)!)
err.write("# kernels:    \(kernels.map { $0.rawValue }.joined(separator: ", "))\n".data(using: .utf8)!)
err.write("# N values:   \(args.nList)\n".data(using: .utf8)!)
err.write("# K values:   \(args.kList)\n".data(using: .utf8)!)
err.write("# timing:     warmup \(warmupNS / 1_000_000)ms, measure \(measureNS / 1_000_000)ms\(args.quick ? " (quick)" : "")\n\n".data(using: .utf8)!)

var allMeasurements: [TopKMeasurement] = []
if args.metric == "jaccard" {
    // One scalar scan per (N, K) cell: no kernel Jaccard op exists; the product
    // serves Jaccard from the brute-force engine only.
    err.write("  metric=jaccard (scalar brute-force scan)\n".data(using: .utf8)!)
    var rng = Harness.SplitMix64(seed: args.seed)
    for n in args.nList {
        for kv in args.kList {
            let m = measureJaccardTopK(&rng, n, kv, warmupNS, measureNS)
            err.write(String(format: "    N=%7d  K=%4d  min: %9lluns  (%llu iters)\n",
                             n, kv, m.nsMin, m.iterations).data(using: .utf8)!)
            allMeasurements.append(m)
        }
    }
    err.write("\n".data(using: .utf8)!)
}
if args.metric == "hamming" {
for k in kernels {
    let kernel = PortableKernel.kernel(of: k)
    if kernel.kind != k {
        err.write("  skipping \(k.rawValue) (dispatcher returned \(kernel.kind.rawValue))\n".data(using: .utf8)!)
        continue
    }
    err.write("  kernel=\(k.rawValue)\n".data(using: .utf8)!)
    var rng = Harness.SplitMix64(seed: args.seed)
    for n in args.nList {
        for kv in args.kList {
            let m = measureTopK(kernel, &rng, n, kv, warmupNS, measureNS)
            err.write(String(format: "    N=%7d  K=%4d  min: %9lluns  (%llu iters)\n",
                             n, kv, m.nsMin, m.iterations).data(using: .utf8)!)
            allMeasurements.append(m)
        }
    }
    err.write("\n".data(using: .utf8)!)
}
}

do {
    try writeJSON(allMeasurements, path: outPath,
                  op: args.metric == "jaccard" ? "jaccard_top_k" : "hamming_top_k",
                  seed: args.seed, warmupNS: warmupNS, measureNS: measureNS,
                  quick: args.quick)
    err.write("  wrote \(outPath)\n".data(using: .utf8)!)
} catch {
    err.write("write failed: \(error)\n".data(using: .utf8)!)
    exit(1)
}
