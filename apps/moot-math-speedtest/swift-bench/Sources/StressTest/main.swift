// StressTest/main.swift
//
// Empirical kernel benchmark sweep. Measures per-(kernel, op,
// batch_size, mode) latency and emits structured JSON for the
// kernel-learned-dispatch decision protocol.
//
// USAGE
//
//   stress-test [--seed <0xhex>]
//               [--op <name>]            (one of: hamming, simhash, or_reduce,
//                                          all; default: all)
//               [--kernel <name> | --all]  (default: --all, which sweeps
//                                          scalar then simd; neon and metal
//                                          run only when named by --kernel)
//               [--out <path>]            (a directory, or a single .json
//                                          path; default:
//                                          apps/moot-math-speedtest/results/
//                                          {date}-{hw}/)
//               [--quick]                 (faster, less stable; for iteration)
//
// MODES
//
//   batched     - the protocol's batched method (default impl is a
//                 loop over the pair-at-a-time op; overrides exist
//                 in SimdKernel and any future SIMD/BNNS/Metal kernel)
//   sequential  - explicit N-call loop of the pair-at-a-time op
//                 from the caller side, no batched method
//
// OUTPUT
//
//   JSON file written to
//     apps/moot-math-speedtest/results/{YYYY-MM-DD}-{hw-slug}/, as
//     {op}-swift.json (unless --out is set).
//
//   The results folder is tracked; a bare run leaves new files in git status.
//   Decision docs cite the date + hardware tag + commit
//   hash that produced the numbers they quote.
//
// FILE LAYOUT
//
//   Each type and helper sits in its own file in this folder. This file
//   holds the top-level code and the constants it reads, plus two pieces
//   that must stay here, so it runs past 150 lines:
//   consumeStressResult writes the top-level stressSink, and
//   defaultOutputDir passes this file's #filePath to BenchPaths.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference

let DEFAULT_SEED: UInt64 = 0xCAFEBABEDEADBEEF
let BATCH_SIZES: [Int] = [1, 2, 4, 8, 16, 32, 64, 128, 256]

// Default per-(kernel, op, batch_size, mode) budget. Full
// sweep is BATCH_SIZES.count * 3 ops * 2 modes * N kernels.
// Each cell needs warmup + measure.
let WARMUP_FULL_NS: UInt64 = 50_000_000   // 50 ms
let MEASURE_FULL_NS: UInt64 = 200_000_000  // 200 ms
let WARMUP_QUICK_NS: UInt64 = 10_000_000   // 10 ms
let MEASURE_QUICK_NS: UInt64 = 40_000_000  // 40 ms

// Consume benchmark results through a non-inlined, unoptimized function so
// the optimizer cannot simply discard the measured work.
nonisolated(unsafe) var stressSink: UInt64 = 0

@inline(never) @_optimize(none)
func consumeStressResult(_ value: UInt64) {
    stressSink ^= value
}

/// Default output folder: apps/moot-math-speedtest/results/{date}-{hw}/.
/// BenchPaths owns the path arithmetic (and its test); this file must stay
/// directly in swift-bench/Sources/StressTest/ for the four-component walk.
func defaultOutputDir() -> String {
    defaultResultsDir(sourceFile: #filePath, date: todayDate(), hardwareTag: Hardware.tag())
}

// ----- main -----

let args = parseArgs()

// Resolve op list
let ops: [Op]
if args.op == "all" {
    ops = [.hammingDistanceBatch, .simhashBlockBatch, .orReduceBatch]
} else {
    guard let o = Op.parseCLI(args.op) else {
        FileHandle.standardError.write("unknown op: \(args.op)\n".data(using: .utf8)!)
        exit(2)
    }
    ops = [o]
}

// Resolve kernel list: a named --kernel is measured alone; with no --kernel
// (or --all) the default sweep, scalar then simd (BenchPaths).
let kernels: [KernelKind]
if let k = args.kernel {
    kernels = [k]
} else {
    kernels = defaultSweepKernels()
}

let (warmupNS, measureNS): (UInt64, UInt64) = args.quick
    ? (WARMUP_QUICK_NS, MEASURE_QUICK_NS)
    : (WARMUP_FULL_NS, MEASURE_FULL_NS)

let outDir: String
let outIsFile: Bool
if let outArg = args.out {
    if outArg.hasSuffix(".json") {
        if ops.count != 1 {
            FileHandle.standardError.write("--out <file.json> requires --op <one-op>\n".data(using: .utf8)!)
            exit(2)
        }
        outDir = outArg
        outIsFile = true
    } else {
        outDir = outArg
        outIsFile = false
    }
} else {
    outDir = defaultOutputDir()
    outIsFile = false
}

let err = FileHandle.standardError
err.write("# stress-test (swift)\n".data(using: .utf8)!)
err.write(String(format: "# seed:          0x%016llx\n", args.seed).data(using: .utf8)!)
err.write("# hardware:      \(Hardware.tag())\n".data(using: .utf8)!)
err.write("# kernels:       \(kernels.map { $0.rawValue }.joined(separator: ", "))\n".data(using: .utf8)!)
err.write("# ops:           \(ops.map { $0.rawValue }.joined(separator: ", "))\n".data(using: .utf8)!)
err.write("# batch sizes:   \(BATCH_SIZES)\n".data(using: .utf8)!)
err.write("# timing:        warmup \(warmupNS / 1_000_000)ms, measure \(measureNS / 1_000_000)ms\(args.quick ? " (quick)" : "")\n\n".data(using: .utf8)!)

for op in ops {
    var allMeasurements: [Measurement] = []

    for k in kernels {
        let kernel = PortableKernel.kernel(of: k)
        if kernel.kind != k {
            err.write("  skipping \(k.rawValue) (requested but dispatcher returned \(kernel.kind.rawValue))\n".data(using: .utf8)!)
            continue
        }
        err.write("  kernel=\(k.rawValue)  op=\(op.rawValue)\n".data(using: .utf8)!)
        var rng = Harness.SplitMix64(seed: args.seed)
        let ms = measureOneOp(op, kernel: kernel, rng: &rng,
                              warmupNS: warmupNS, measureNS: measureNS)
        allMeasurements.append(contentsOf: ms)
    }

    let filePath: String
    if outIsFile {
        filePath = outDir
    } else {
        do {
            try FileManager.default.createDirectory(
                atPath: outDir,
                withIntermediateDirectories: true)
        } catch {
            err.write("failed to create output dir \(outDir): \(error)\n".data(using: .utf8)!)
            exit(1)
        }
        filePath = "\(outDir)/\(op.cliName)-swift.json"
    }

    do {
        try writeJSON(allMeasurements, path: filePath, op: op,
                      seed: args.seed, warmupNS: warmupNS, measureNS: measureNS,
                      quick: args.quick)
        err.write("  wrote \(filePath)\n\n".data(using: .utf8)!)
    } catch {
        err.write("write failed: \(error)\n".data(using: .utf8)!)
        exit(1)
    }
}
