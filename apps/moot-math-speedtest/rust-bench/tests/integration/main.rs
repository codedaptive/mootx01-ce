//! Integration tests for the Rust bench binaries: each one starts a built
//! executable as a child process or writes real files.
//!
//! The child-process tests pin a bench's exit code and stderr. Exit 2 is an
//! argument or usage error, reported before any timing starts. Exit 1 is a
//! runtime failure: an output path that cannot be created, a vector file that
//! cannot be read, or a vector file whose expected results fail the conformance
//! check. A panic exits 101 and a signal leaves no exit code, so
//! `status.code() == Some(N)` also rules out a crash.
//!
//! Every child runs with its working directory in a fresh scratch folder and
//! passes `--out` into it. Without `--out` the bins write into the tracked
//! `apps/moot-math-speedtest/results/` folder (the default path is built from
//! `CARGO_MANIFEST_DIR`), so no test here may leave `--out` out.
//!
//! The modules cover ml-bench, topk-bench and catalog-bench failure paths
//! (ml_bench_failures.rs, topk_bench_failures.rs, catalog_bench_failures.rs);
//! fdc-bench child-process runs and two library output tests on real scratch
//! files (fdc_bench.rs); platform.arch checks (platform_arch.rs); the default
//! kernel sweep of stress-test and topk-bench (kernel_sweep.rs); and what
//! `--kernel avx512` writes for each op and metric, SPEC § 5 B-3
//! (avx512_kernel.rs). Their shared helpers are in support.rs.
//!
//! The fdc output tests have camelCase twins in the Swift BenchPathsTests suite:
//! fdcBenchCreatesMissingOutParent and fdcBenchUnwritableOutMessageNamesPath in
//! ReportWriteTests.swift. The other twins, among them
//! fdcBenchUnwritableOutExitsOne, fdcBenchReconcilesOnlyTheScratchLatticeTable,
//! fdcBenchReportNamesExactlyTheSharedWorkloads,
//! stressTestReportArchIsTheCompileTarget and catalogBenchReportArchIsTheCompileTarget,
//! live in swift-bench/Tests/Integration/BenchFailureTests/, in
//! FailureParityTests+FDCBench.swift and FailureParityTests+PlatformArch.swift;
//! keep the two lists in step.
//!
//! Run with `make test-one DIR=apps/moot-math-speedtest/rust-bench GROUP=integration`.

mod support;

mod avx512_kernel;
mod catalog_bench_failures;
mod fdc_bench;
mod kernel_sweep;
mod ml_bench_failures;
mod platform_arch;
mod topk_bench_failures;
