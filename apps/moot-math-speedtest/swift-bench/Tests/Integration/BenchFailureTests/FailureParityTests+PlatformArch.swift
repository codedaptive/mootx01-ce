// Tests/Integration/BenchFailureTests/FailureParityTests+PlatformArch.swift
//
// The report's platform.arch field names the compile target, for stress-test and
// catalog-bench.

import Foundation
import Testing

extension FailureParityTests {

    private func expectCompileTargetArch(_ path: String,
                                         sourceLocation: SourceLocation = #_sourceLocation) throws {
        let data = try Data(contentsOf: URL(fileURLWithPath: path))
        let report = try #require(JSONSerialization.jsonObject(with: data) as? [String: Any],
                                  sourceLocation: sourceLocation)
        let platform = try #require(report["platform"] as? [String: Any], sourceLocation: sourceLocation)
        let arch = try #require(platform["arch"] as? String, sourceLocation: sourceLocation)
        #if arch(arm64)
        #expect(arch == "aarch64", sourceLocation: sourceLocation)
        #elseif arch(x86_64)
        #expect(arch == "x86_64", sourceLocation: sourceLocation)
        #else
        #error("Add the schema's architecture literal for this compile target")
        #endif
    }

    @Test func stressTestReportArchIsTheCompileTarget() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let out = box.path("s.json")
        let run = try await runBench(
            Bench.stress, ["--op", "hamming", "--kernel", "scalar", "--quick", "--out", out],
            logs: box.logs)
        expectExit(run, 0)
        expectWritten(out)
        try expectCompileTargetArch(out)
    }

    @Test func catalogBenchReportArchIsTheCompileTarget() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let vectors = canonicalVectorsDirectory()
        try #require(FileManager.default.fileExists(atPath: vectors.path),
                     "canonical vectors folder is missing: \(vectors.path)")
        let out = box.path("c.json")
        let run = try await runBench(
            Bench.catalog,
            ["--vectors", vectors.path, "--primitive", catalogPrimitive, "--quick", "--out", out],
            logs: box.logs)
        expectExit(run, 0)
        expectWritten(out)
        try expectCompileTargetArch(out)
    }
}
