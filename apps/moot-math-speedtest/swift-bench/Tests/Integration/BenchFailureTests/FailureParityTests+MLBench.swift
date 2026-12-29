// Tests/Integration/BenchFailureTests/FailureParityTests+MLBench.swift
//
// ml-bench failure paths: usage errors exit 2, an unwritable `--out` exits 1, and
// a missing `--out` parent is created.

import Foundation
import Testing

extension FailureParityTests {

    /// `--seed` with no value is a usage error: exit 2 and the usage line. The
    /// `--out` before it keeps any run that got past the parser inside the sandbox.
    @Test func mlBenchSeedAsLastArgumentExitsWithUsage() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let run = try await runBench(Bench.ml, ["--out", box.path("ml.json"), "--seed"], logs: box.logs)
        expectExit(run, 2)
        expectStderr(run, contains: "usage: ml-bench")
    }

    /// `--algorithm` with no value is a usage error: exit 2 and the usage line.
    @Test func mlBenchAlgorithmAsLastArgumentExitsWithUsage() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let run = try await runBench(Bench.ml, ["--out", box.path("ml.json"), "--algorithm"], logs: box.logs)
        expectExit(run, 2)
        expectStderr(run, contains: "usage: ml-bench")
    }

    /// `--out` with no value is a usage error: exit 2 and the usage line. The
    /// earlier `--out` points into the sandbox, so a run that got past the parser
    /// would write there, not into results/.
    @Test func mlBenchOutAsLastArgumentExitsWithUsage() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let run = try await runBench(Bench.ml, ["--out", box.path("ml.json"), "--out"], logs: box.logs)
        expectExit(run, 2)
        expectStderr(run, contains: "usage: ml-bench")
    }

    /// An algorithm name that is not in the registry is a usage error, reported
    /// before any work. No output file is written.
    @Test func mlBenchUnknownAlgorithmExitsWithUsage() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let run = try await runBench(
            Bench.ml,
            ["--algorithm", "no_such_algorithm", "--quick", "--out", box.path("ml.json")],
            logs: box.logs)
        expectExit(run, 2)
        expectStderr(run, contains: "unknown algorithm: no_such_algorithm")
        expectStderr(run, contains: "usage: ml-bench")
        expectNotWritten(box.path("ml.json"))
    }

    /// A missing folder above `--out` is created, and the run writes the file there.
    /// Uses `composite_distance` to keep the output-handling test inexpensive.
    @Test func mlBenchCreatesMissingOutParent() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let run = try await runBench(
            Bench.ml,
            ["--algorithm", "composite_distance", "--quick", "--out", box.path("a/b/ml.json")],
            logs: box.logs)
        expectExit(run, 0)
        expectWritten(box.path("a/b/ml.json"))
    }

    /// An `--out` whose folder is a regular file cannot be written. The run exits
    /// 1, a normal exit, and the error names the path it could not write.
    /// Uses `composite_distance` to keep the output-handling test inexpensive.
    @Test func mlBenchUnwritableOutExitsOne() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        try box.makeFile("blocker")
        let target = box.path("blocker/ml.json")
        let run = try await runBench(
            Bench.ml,
            ["--algorithm", "composite_distance", "--quick", "--out", target],
            logs: box.logs)
        expectExit(run, 1)
        expectStderr(run, contains: target)
    }
}
