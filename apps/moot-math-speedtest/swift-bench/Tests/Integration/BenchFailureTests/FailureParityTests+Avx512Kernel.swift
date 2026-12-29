// Tests/Integration/BenchFailureTests/FailureParityTests+Avx512Kernel.swift
//
// What `--kernel avx512` writes for each stress-test op and topk-bench metric
// (SPEC B-3): the Swift port has no avx512 kernel, so no run writes an avx512
// cell and every run exits 0.

import Foundation
import Testing

extension FailureParityTests {

    /// Runs stress-test with `--kernel avx512` on the one op `op` (its `--op` name),
    /// quick timing, and a sandbox `.json` for `--out`. The skip leaves nothing to
    /// time. If a measurement starts, `--quick` uses 9 batch sizes x 2 modes x
    /// 50 ms of timing windows.
    private func runStressAvx512(op: String, _ box: Sandbox) async throws -> (BenchRun, String) {
        let out = box.path("s.json")
        let run = try await runBench(
            Bench.stress,
            ["--op", op, "--quick", "--kernel", "avx512", "--out", out],
            logs: box.logs)
        return (run, out)
    }

    /// `stress-test --kernel avx512 --op hamming`: Hamming is the op family an
    /// avx512 kernel accelerates (SPEC B-3), so the bench lets the dispatcher
    /// decide. The Swift dispatcher returns the scalar kernel for avx512 on every
    /// host, so the run writes no avx512 cell, prints the skip line and exits 0. Only
    /// the skip branch runs in this port.
    @Test func stressTestAvx512HammingCellFollowsDispatcher() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let (run, out) = try await runStressAvx512(op: "hamming", box)
        try expectAvx512Skipped(run, out, skipLine: stressAvx512SkipLine)
    }

    /// `stress-test --kernel avx512 --op simhash` writes no avx512 cell, prints the
    /// skip line and exits 0 (SPEC B-3: simhash is not a Hamming-family op).
    @Test func stressTestAvx512SimhashWritesNoAvx512Cell() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let (run, out) = try await runStressAvx512(op: "simhash", box)
        try expectAvx512Skipped(run, out, skipLine: stressAvx512SkipLine)
    }

    /// `stress-test --kernel avx512 --op or_reduce` writes no avx512 cell, prints
    /// the skip line and exits 0 (SPEC B-3: or_reduce is not a Hamming-family op).
    @Test func stressTestAvx512OrReduceWritesNoAvx512Cell() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let (run, out) = try await runStressAvx512(op: "or_reduce", box)
        try expectAvx512Skipped(run, out, skipLine: stressAvx512SkipLine)
    }

    /// `topk-bench --kernel avx512` with metric hamming: `hamming_top_k` is a
    /// Hamming op, so the dispatcher decides, as for stress-test. The Swift
    /// dispatcher returns the scalar kernel, so the run writes no avx512 cell,
    /// prints the skip line and exits 0. `--n 256 --k 1` and quick timing keep a run
    /// that did measure to one 50 ms cell.
    @Test func topkBenchAvx512HammingCellFollowsDispatcher() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let out = box.path("t.json")
        let run = try await runBench(
            Bench.topK,
            ["--metric", "hamming", "--quick", "--kernel", "avx512",
             "--n", "256", "--k", "1", "--out", out],
            logs: box.logs)
        try expectAvx512Skipped(run, out, skipLine: topkAvx512SkipLine)
    }

    /// `topk-bench --metric jaccard --kernel avx512` writes no avx512 cell and exits
    /// 0. The jaccard metric has no kernel op: it ignores `--kernel`, runs one
    /// brute-force SubstrateTypes Jaccard pass and labels its cells `scalar`, the
    /// code that actually ran. So the report holds `scalar` cells only, and no skip
    /// line is printed. `--n 256 --k 1` and quick timing make one 50 ms cell.
    @Test func topkBenchAvx512JaccardWritesNoAvx512Cell() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let out = box.path("t.json")
        let run = try await runBench(
            Bench.topK,
            ["--metric", "jaccard", "--quick", "--kernel", "avx512",
             "--n", "256", "--k", "1", "--out", out],
            logs: box.logs)
        expectExit(run, 0)
        expectStderr(run, contains: "metric=jaccard (scalar brute-force scan)")
        #expect(!run.stderr.contains("skipping avx512"),
                "--metric jaccard printed an avx512 skip line; stderr: \(run.stderr)")
        try #require(FileManager.default.fileExists(atPath: out),
                     "\(out) was not written; stderr: \(run.stderr)")
        let kernels = try reportKernelNames(out)
        #expect(!kernels.contains("avx512"),
                "--metric jaccard --kernel avx512 wrote an avx512 cell: kernels \(kernels)")
        #expect(kernels == ["scalar"],
                "--metric jaccard --kernel avx512 wrote kernels \(kernels), expected [scalar]")
    }
}
