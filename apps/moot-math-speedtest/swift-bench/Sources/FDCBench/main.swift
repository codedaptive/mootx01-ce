// FDCBench/main.swift
//
// Top-level code of fdc-bench: argument parsing, the cold-start probe, the
// measurement loop over the FDC workloads, and the report write.

import Foundation
import BenchPaths
import Harness
import LatticeLib

var quick = false
var outPath: String?
var i = 1
while i < CommandLine.arguments.count {
    switch CommandLine.arguments[i] {
    case "--quick": quick = true
    case "--out": i += 1; guard i < CommandLine.arguments.count else { usage() }; outPath = CommandLine.arguments[i]
    case "--help", "-h": usage()
    default: usage()
    }
    i += 1
}

// A global from another module initializes lazily on first use. Read it here,
// before the cold-start timer, so building the workload texts is not timed.
let workloads = fdcWorkloads

let coldStart = DispatchTime.now().uptimeNanoseconds
_ = FDC.encode(workloads[0].text)
let coldStartNs = DispatchTime.now().uptimeNanoseconds - coldStart
guard FDC.isAvailable else { fputs("FDC artifacts unavailable\n", stderr); exit(1) }

let warmupMs = quick ? 5 : 30
let measureMs = quick ? 20 : 120
var rows: [Measurement] = []
for (name, text) in workloads {
    let operations: [(String, () -> Int)] = [
        ("encode", { FDC.encode(text)?.count ?? 0 }),
        ("encode_anchor_no_record", {
            let kind: FDCContentKind = name == "code" ? .code : .text
            let answer = FDC.encodeAnchor(text, contentKind: kind, recordNovel: false)
            return (answer.code?.count ?? 0) ^ (answer.conceptQID?.count ?? 0)
        }),
        ("semantic_candidates_8", { FDC.semanticCandidates(text, limit: 8).reduce(0) { $0 ^ $1.code.count ^ Int(truncatingIfNeeded: $1.score) } }),
        ("semantic_decision", { FDC.semanticDecision(text).map { $0.code.count ^ Int(truncatingIfNeeded: $0.score) } ?? 0 }),
    ]
    for (operation, body) in operations {
        let t = timed(warmupNs: UInt64(warmupMs) * 1_000_000, measureNs: UInt64(measureMs) * 1_000_000, body)
        rows.append(Measurement(operation: operation, workload: name, bytes: text.utf8.count,
                                tokens: text.split(whereSeparator: { $0.isWhitespace }).count,
                                iterations: t.0, nsPerCallMin: t.1, nsPerCallMean: t.2, nsPerCallStddev: t.3))
        print("  \(operation) \(name): \(t.1) ns")
    }
}

let now = ISO8601DateFormatter().string(from: Date())
let report = Report(date: String(now.prefix(10)), generatedAt: now, hardwareTag: Hardware.tag(), commitSha: gitCommit(),
                    classifierVersion: FDC.classifierVersion, dataVersion: FDC.dataVersion,
                    semanticModelVersion: FDC.semanticModelVersion, semanticModelSHA256: FDC.semanticModelSHA256,
                    coldStartNs: coldStartNs, timing: ["warmup_ms": warmupMs, "measure_ms": measureMs],
                    quickMode: quick, measurements: rows)
let encoder = JSONEncoder(); encoder.outputFormatting = [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
// Default: the dated folder under apps/moot-math-speedtest/results/. `now` is UTC.
let destination = outPath ?? defaultResultsFile(
    sourceFile: #filePath, date: String(now.prefix(10)),
    hardwareTag: Hardware.tag(), fileName: "fdc-swift.json")
if let failure = writeReport(tool: "fdc-bench", to: destination, encode: { try encoder.encode(report) }) {
    fputs(failure.message + "\n", stderr)
    exit(failure.exitCode)
}
print("  wrote \(destination)")
