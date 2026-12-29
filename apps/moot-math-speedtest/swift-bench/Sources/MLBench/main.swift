// MLBench/main.swift
//
// SubstrateML algorithm benchmark sweep. Measures per-(algorithm,
// size, params) latency for the 15 SubstrateML algorithms plus the
// GLK matrix_decayed_projection maintenance pass and the §8.3
// qid_adjacency BFS distance (17 total) — the
// cold-path / dreaming-daemon math — and emits structured JSON.
//
// Schema: ml-1. See apps/moot-math-speedtest/SCHEMA.md.
//
// Each type, helper and measure function sits in its own file in this
// folder. This file holds the top-level code, the constants it reads,
// blackHole (it writes the top-level blackHoleSink) and runIf (it reads the
// top-level run settings).

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

let DEFAULT_SEED: UInt64 = 0xCAFEBABEDEADBEEF
let WARMUP_FULL_NS: UInt64 = 50_000_000   // 50 ms
let MEASURE_FULL_NS: UInt64 = 200_000_000  // 200 ms
let WARMUP_QUICK_NS: UInt64 = 5_000_000    // 5 ms
let MEASURE_QUICK_NS: UInt64 = 20_000_000  // 20 ms

/// Prevent optimized builds from deleting pure benchmark work whose return
/// value is otherwise unused; a plain `_ =` discard does not prevent that.
nonisolated(unsafe) var blackHoleSink: UInt8 = 0

@inline(never)
@_optimize(none)
func blackHole<T>(_ value: T) {
    withUnsafeBytes(of: value) { bytes in
        if let first = bytes.first { blackHoleSink ^= first }
    }
    _fixLifetime(value)
}

let args = Array(CommandLine.arguments.dropFirst())
var seed = DEFAULT_SEED
var algorithm: String? = nil
var outArg: String? = nil
var quick = false
var i = 0
while i < args.count {
    let arg = args[i]
    switch arg {
    case "--seed":
        i += 1
        guard i < args.count else { usage() }
        seed = parseSeed(args[i])
    case "--algorithm":
        i += 1
        guard i < args.count else { usage() }
        algorithm = args[i]
    case "--out":
        i += 1
        guard i < args.count else { usage() }
        outArg = args[i]
    case "--quick":     quick = true
    case "--help", "-h": usage()
    default: FileHandle.standardError.write("unknown arg: \(arg)\n".data(using: .utf8)!); usage()
    }
    i += 1
}

// Validation and dispatch share one registry so accepted names always run a group.
let algorithms: [(name: String, measure: (inout SplitMix64SW, UInt64, UInt64) -> [Measurement])] = [
    ("anomaly", measureAnomaly),
    ("bradley_terry", measureBradleyTerry),
    ("community_detection", measureCommunityDetection),
    ("composite_distance", measureCompositeDistance),
    ("eigenvalue_centrality", measureEigenvalueCentrality),
    ("feature_extractors", measureFeatureExtractors),
    ("fft", measureFFT),
    ("float_simhash", measureFloatSimHash),
    ("info_theory", measureInfoTheory),
    ("lattice_distance", measureLatticeDistance),
    ("llm_calibration", measureLLMCalibration),
    ("moment_summary", measureMomentSummary),
    ("nmf", measureNMF),
    ("random_walks", measureRandomWalks),
    ("temporal_compression", measureTemporalCompression),
    ("qid_adjacency", measureQIDAdjacency),
    ("matrix_decayed_projection", measureMatrixDecayedProjection),
]
let want = algorithm ?? "all"
guard want == "all" || algorithms.contains(where: { $0.name == want }) else {
    FileHandle.standardError.write("unknown algorithm: \(want)\n".data(using: .utf8)!)
    usage()
}
let wu = quick ? WARMUP_QUICK_NS : WARMUP_FULL_NS
let me = quick ? MEASURE_QUICK_NS : MEASURE_FULL_NS

print("ml-bench (Swift) seed=0x\(String(seed, radix: 16)) algorithm=\(want) \(quick ? "[quick]" : "")")

var rng = SplitMix64SW(seed: seed)
var all: [Measurement] = []
let wantAll = want == "all"

@MainActor func runIf(_ name: String, _ fn: (inout SplitMix64SW, UInt64, UInt64) -> [Measurement]) {
    if wantAll || want == name {
        let ms = fn(&rng, wu, me)
        for m in ms {
            print("  \(m.algorithm.padding(toLength: 32, withPad: " ", startingAt: 0)) \(m.params.padding(toLength: 40, withPad: " ", startingAt: 0)) min=\(String(format: "%10llu", m.nsPerCallMin))ns iters=\(m.iterations)")
        }
        all.append(contentsOf: ms)
    }
}

for (name, measure) in algorithms {
    runIf(name, measure)
}

let df = DateFormatter()
df.dateFormat = "yyyy-MM-dd"
df.timeZone = TimeZone(identifier: "UTC")
let date = df.string(from: Date())
let hw = Hardware.tag()

let out: URL
if let oa = outArg {
    var url = URL(fileURLWithPath: oa)
    var isDir: ObjCBool = false
    let exists = FileManager.default.fileExists(atPath: url.path, isDirectory: &isDir)
    if (exists && isDir.boolValue) || url.pathExtension.isEmpty {
        url = url.appendingPathComponent("substrate_ml-swift.json")
    }
    out = url
} else {
    // Default: the dated folder under apps/moot-math-speedtest/results/.
    out = URL(fileURLWithPath: defaultResultsFile(
        sourceFile: #filePath, date: date, hardwareTag: hw, fileName: "substrate_ml-swift.json"))
}

do {
    try writeReport(out: out, seed: seed, quick: quick, measurements: all)
} catch {
    FileHandle.standardError.write("ml-bench: cannot write \(out.path): \(error)\n".data(using: .utf8)!)
    exit(1)
}
print("")
print("  wrote \(out.path)")
