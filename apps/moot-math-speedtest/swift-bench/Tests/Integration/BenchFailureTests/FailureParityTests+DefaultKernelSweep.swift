// Tests/Integration/BenchFailureTests/FailureParityTests+DefaultKernelSweep.swift
//
// The default kernel sweep: stress-test and topk-bench run without `--kernel`
// write `scalar` then `simd`, and an explicit `--kernel neon` still reaches the
// NEON kernel.

import Foundation
import Testing

extension FailureParityTests {

    /// Runs stress-test with no `--kernel`, so the default sweep runs. The grid is
    /// kept small: one op, quick timing, and `--out` pointing at a sandbox `.json`.
    /// Each kernel uses 9 batch sizes x 2 modes x 50 ms of timing windows.
    @Test func stressTestDefaultKernelsAreScalarAndSimd() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let out = box.path("s.json")
        let run = try await runBench(
            Bench.stress,
            ["--op", "hamming", "--quick", "--out", out],
            logs: box.logs)
        try expectDefaultKernels(run, out)
    }

    /// Runs topk-bench with no `--kernel`, so the default sweep runs. `--n 256` and
    /// `--k 1,4` make two cells per kernel, each 50 ms of timing windows in quick
    /// mode.
    @Test func topkBenchDefaultKernelsAreScalarAndSimd() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let out = box.path("t.json")
        let run = try await runBench(
            Bench.topK,
            ["--quick", "--n", "256", "--k", "1,4", "--out", out],
            logs: box.logs)
        try expectDefaultKernels(run, out)
    }

    /// An explicit `--kernel neon` still reaches the NEON kernel that the default
    /// sweep leaves out. Swift-only: the Rust port has no NEON kernel.
    ///
    /// stress-test hands the name to `PortableKernel.kernel(of:)`
    /// (GeniusLocusReference, glref-swift-PortableKernel.swift), which returns
    /// `NeonKernel()`, kind `neon`, wherever the `simd` module imports: every Apple
    /// build, arm64 and x86_64 alike. Where `simd` does not import it returns
    /// `ScalarKernel()`; stress-test then sees a kind other than the one requested,
    /// writes no neon cell, prints `skipping neon (requested but dispatcher returned
    /// scalar)` and still exits 0, with an empty `measurements` array. The test
    /// asserts the branch this build compiles, under the same `canImport(simd)`
    /// condition the dispatcher uses. One kernel uses 9 batch sizes x 2 modes x
    /// 50 ms of quick timing windows.
    @Test func stressTestExplicitNeonKernelStillRuns() async throws {
        let box = try Sandbox()
        defer { box.remove() }
        let out = box.path("s.json")
        let run = try await runBench(
            Bench.stress,
            ["--op", "hamming", "--quick", "--kernel", "neon", "--out", out],
            logs: box.logs)
        expectExit(run, 0)
        try #require(FileManager.default.fileExists(atPath: out),
                     "\(out) was not written; stderr: \(run.stderr)")
        let kernels = try reportKernelNames(out)
        #if canImport(simd)
        #expect(kernels == ["neon"], "explicit --kernel neon wrote kernels \(kernels)")
        expectStderr(run, contains: "kernel=neon  op=hamming_distance_batch")
        #else
        #expect(kernels.isEmpty, "a build without simd wrote kernels \(kernels)")
        expectStderr(run, contains: "skipping neon (requested but dispatcher returned scalar)")
        #endif
    }
}
