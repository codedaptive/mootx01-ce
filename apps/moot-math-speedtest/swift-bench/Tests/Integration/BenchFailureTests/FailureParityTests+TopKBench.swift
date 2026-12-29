// Tests/Integration/BenchFailureTests/FailureParityTests+TopKBench.swift
//
// topk-bench list-flag failures: a bad `--n` or `--k` list exits 2 and names the
// list.

import Foundation
import Testing

extension FailureParityTests {

    /// Runs topk-bench with `arguments` followed by the flags every topk case
    /// shares: quick timing, the scalar kernel, and an `--out` in the sandbox.
    private func runTopK(_ arguments: [String], _ box: Sandbox) async throws -> BenchRun {
        try await runBench(
            Bench.topK,
            arguments + ["--quick", "--kernel", "scalar", "--out", box.path("t.json")],
            logs: box.logs)
    }

    /// An empty element between commas is not a number. The run exits 2 and names
    /// the `--n` list.
    @Test func topkBenchRejectsEmptyNElement() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let run = try await runTopK(["--n", "1,,2"], box)
        expectExit(run, 2)
        expectStderr(run, contains: "invalid --n list")
    }

    /// An empty `--n` list is not a list of sizes. The run exits 2 and names the
    /// `--n` list.
    @Test func topkBenchRejectsEmptyNList() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let run = try await runTopK(["--n", ""], box)
        expectExit(run, 2)
        expectStderr(run, contains: "invalid --n list")
    }

    /// A negative size is not a valid `--n` value. The run exits 2 and names the
    /// `--n` list.
    @Test func topkBenchRejectsNegativeN() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let run = try await runTopK(["--n", "-1"], box)
        expectExit(run, 2)
        expectStderr(run, contains: "invalid --n list")
    }

    /// An empty element between commas in `--k` is rejected. The run exits 2 and
    /// names the `--k` list. `--n` is pinned small so that a run which accepts the
    /// list still finishes quickly; the default `--n` sweep does not.
    @Test func topkBenchRejectsEmptyKElement() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let run = try await runTopK(["--n", "16", "--k", "1,,2"], box)
        expectExit(run, 2)
        expectStderr(run, contains: "invalid --k list")
    }

    /// An empty `--k` list is rejected. The run exits 2 and names the `--k` list.
    @Test func topkBenchRejectsEmptyKList() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let run = try await runTopK(["--k", ""], box)
        expectExit(run, 2)
        expectStderr(run, contains: "invalid --k list")
    }

    /// A negative K is not a valid `--k` value. The run exits 2 and names the
    /// `--k` list.
    @Test func topkBenchRejectsNegativeK() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let run = try await runTopK(["--k", "-1"], box)
        expectExit(run, 2)
        expectStderr(run, contains: "invalid --k list")
    }
}
