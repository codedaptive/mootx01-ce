// Tests/Integration/BenchFailureTests/FailureParityTests+CatalogBench.swift
//
// catalog-bench failure paths: a missing, unreadable or non-conforming vector
// file exits 1 with no report, an unwritable `--out` exits 1, and a missing
// `--out` parent is created.

import Foundation
import Testing

extension FailureParityTests {

    /// A vector folder with no file for the primitive exits 1, a normal exit. The
    /// error names the missing file, and no output is written.
    @Test func catalogBenchMissingVectorFileExitsOne() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        try box.makeFolder("empty")
        let run = try await runBench(
            Bench.catalog,
            ["--vectors", box.path("empty"), "--primitive", catalogPrimitive,
             "--quick", "--out", box.path("c.json")],
            logs: box.logs)
        expectExit(run, 1)
        expectStderr(run, contains: "\(catalogPrimitive).json")
        expectNotWritten(box.path("c.json"))
    }

    /// A vector file that is not JSON exits 1, a normal exit. The error names the
    /// file, and no output is written.
    @Test func catalogBenchUnreadableVectorFileExitsOne() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        try box.makeFile("v/\(catalogPrimitive).json", contents: "not json")
        let run = try await runBench(
            Bench.catalog,
            ["--vectors", box.path("v"), "--primitive", catalogPrimitive,
             "--quick", "--out", box.path("c.json")],
            logs: box.logs)
        expectExit(run, 1)
        expectStderr(run, contains: "\(catalogPrimitive).json")
        expectNotWritten(box.path("c.json"))
    }

    /// A vector that fails conformance exits 1, reports the primitive, and writes
    /// no report rather than treating the file as unreadable.
    @Test func catalogBenchConformanceFailureExitsOne() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let vectors = canonicalVectorsDirectory()
        try #require(FileManager.default.fileExists(atPath: vectors.path),
                     "canonical vectors folder is missing: \(vectors.path)")
        let original = try String(contentsOf: vectors.appendingPathComponent("bitwise.json"), encoding: .utf8)
        var modified = original
        let result = "\"result\": \"0x00a0483c8000002c520092c44504a2080801008f45010d0337462141801099c0\""
        let range = try #require(modified.range(of: result), "first bitwise result is missing")
        modified.replaceSubrange(range, with: "\"result\": \"0x00a0483c8000002c520092c44504a2080801008f45010d0337462141801099c1\"")
        try #require(modified != original, "bitwise vector was not changed")
        try box.makeFile("v/bitwise.json", contents: modified)
        let run = try await runBench(
            Bench.catalog,
            ["--vectors", box.path("v"), "--primitive", catalogPrimitive,
             "--quick", "--out", box.path("c.json")],
            logs: box.logs)
        expectExit(run, 1)
        expectStderr(run, contains: "conformance prerequisite failed for \(catalogPrimitive)")
        #expect(!run.stderr.contains("cannot read"), "stderr: \(run.stderr)")
        expectNotWritten(box.path("c.json"))
    }

    /// A missing folder above `--out` is created, and the run writes the file there.
    /// The vectors are the repository's canonical set.
    @Test func catalogBenchCreatesMissingOutParent() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let vectors = canonicalVectorsDirectory()
        try #require(FileManager.default.fileExists(atPath: vectors.path),
                     "canonical vectors folder is missing: \(vectors.path)")
        let run = try await runBench(
            Bench.catalog,
            ["--vectors", vectors.path, "--primitive", catalogPrimitive,
             "--quick", "--out", box.path("a/b/c.json")],
            logs: box.logs)
        expectExit(run, 0)
        expectWritten(box.path("a/b/c.json"))
    }

    /// An `--out` whose folder is a regular file cannot be written. The run exits
    /// 1, a normal exit, and the error names the path it could not write.
    @Test func catalogBenchUnwritableOutExitsOne() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        try box.makeFile("blocker")
        let vectors = canonicalVectorsDirectory()
        try #require(FileManager.default.fileExists(atPath: vectors.path),
                     "canonical vectors folder is missing: \(vectors.path)")
        let target = box.path("blocker/c.json")
        let run = try await runBench(
            Bench.catalog,
            ["--vectors", vectors.path, "--primitive", catalogPrimitive,
             "--quick", "--out", target],
            logs: box.logs)
        expectExit(run, 1)
        expectStderr(run, contains: target)
    }
}
