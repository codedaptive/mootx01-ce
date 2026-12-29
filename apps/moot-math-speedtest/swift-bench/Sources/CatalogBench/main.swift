// CatalogBench/main.swift
//
// Top-level code of catalog-bench: argument parsing, the conformance
// prerequisite and timing loop per primitive, and the report write.

import Foundation
import BenchPaths
import Harness

var vectorRoot: String?
var primitive: String?
var outPath: String?
var quick = false
let args = CommandLine.arguments
var index = 1
while index < args.count {
    switch args[index] {
    case "--vectors": index += 1; guard index < args.count else { usage() }; vectorRoot = args[index]
    case "--primitive": index += 1; guard index < args.count else { usage() }; primitive = args[index]
    case "--out": index += 1; guard index < args.count else { usage() }; outPath = args[index]
    case "--quick": quick = true
    case "--help", "-h": usage()
    default: usage()
    }
    index += 1
}
guard let vectorRoot else { usage() }

let descriptors: [PrimitiveDescriptor]
if let primitive {
    guard let descriptor = PrimitiveRegistry.find(primitive) else {
        fputs("unknown primitive: \(primitive)\n", stderr)
        exit(2)
    }
    descriptors = [descriptor]
} else {
    descriptors = PrimitiveRegistry.all
}

let warmupMs = quick ? 5 : 30
let measureMs = quick ? 20 : 120
var measurements: [Measurement] = []
for descriptor in descriptors {
    let path = URL(fileURLWithPath: vectorRoot).appendingPathComponent("\(descriptor.name).json")
    do {
        let text = try String(contentsOf: path, encoding: .utf8)
        let file = try JSONReader.parseVectorFile(text)
        let initial = try descriptor.validate(file)
        guard initial.passed else {
            fputs("conformance prerequisite failed for \(descriptor.name)\n", stderr)
            exit(1)
        }
        let timed: (Int, UInt64, UInt64, UInt64)
        do {
            timed = try measure(
                warmupNs: UInt64(warmupMs) * 1_000_000,
                measureNs: UInt64(measureMs) * 1_000_000
            ) {
                let result = try descriptor.validate(file)
                guard result.passed else { throw CatalogBenchError.validationDrift(descriptor.name) }
                return result.crcActual
            }
        } catch {
            // Once the prerequisite passes, any validation failure during timing is drift.
            fputs("catalog-bench: validation drift in \(descriptor.name)\n", stderr)
            exit(1)
        }
        let row = Measurement(
            primitive: descriptor.name,
            cookbookSection: descriptor.cookbookSection,
            casesPerIteration: file.cases.count,
            iterations: timed.0,
            nsPerBatchMin: timed.1,
            nsPerBatchMean: timed.2,
            nsPerBatchStddev: timed.3,
            nsPerCaseMin: file.cases.isEmpty ? 0 : Double(timed.1) / Double(file.cases.count)
        )
        measurements.append(row)
        print(String(format: "  %-30s %4d cases  %10llu ns/batch  %10.1f ns/case",
                     (descriptor.name as NSString).utf8String!, file.cases.count, timed.1, row.nsPerCaseMin))
    } catch {
        fputs("catalog-bench: cannot read \(path.path): \(error)\n", stderr)
        exit(1)
    }
}

let iso = ISO8601DateFormatter()
let generatedAt = iso.string(from: Date())
let report = Report(
    date: String(generatedAt.prefix(10)),
    generatedAt: generatedAt,
    hardwareTag: Hardware.tag(),
    commitSha: gitCommit(),
    vectorRoot: vectorRoot,
    timing: Timing(warmupMs: warmupMs, measureMs: measureMs, quickMode: quick),
    platform: Platform(arch: platformArch(), os: "macos"),
    measurements: measurements
)
let encoder = JSONEncoder()
encoder.outputFormatting = [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
// Default: the dated folder under apps/moot-math-speedtest/results/.
let destination = outPath ?? defaultResultsFile(
    sourceFile: #filePath, date: report.date,
    hardwareTag: report.hardwareTag, fileName: "catalog-swift.json")
do {
    let data = try encoder.encode(report)
    let url = URL(fileURLWithPath: destination)
    try FileManager.default.createDirectory(
        at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
    try data.write(to: url, options: .atomic)
} catch {
    fputs("catalog-bench: cannot write \(destination): \(error)\n", stderr)
    exit(1)
}
print("  wrote \(destination)")
