// Tests/Integration/BenchFailureTests/FailureParityTests.swift
//
// These tests are in the Swift integration group: run them with
// `make test-one DIR=apps/moot-math-speedtest/swift-bench GROUP=integration`.
//
// Failure-path parity for the Swift bench executables. Most tests run a built
// executable as a subprocess and pin how it ends on bad input:
//   - a usage error exits 2 and names the usage line or the bad list;
//   - an input that cannot be read, or an output that cannot be written, exits 1
//     and names the path;
//   - a vector failing its conformance check exits 1 and names the primitive;
//   - a missing output folder is created and the run exits 0.
// A crash (a Swift trap, or an error that escapes top-level code) ends the process
// by signal, not by exit status, and fails the test whatever the status would have
// been.
//
// The same harness pins the default kernel sweep: stress-test and topk-bench run
// without `--kernel` write `scalar` and `simd` cells and no others, and an explicit
// `--kernel neon` still reaches the NEON kernel. It also pins `--kernel avx512`
// (SPEC B-3): the Swift port has no avx512 kernel, so stress-test and topk-bench
// write no `avx512` cell for any op or metric and still exit 0.
//
// The harness also checks fdc-bench runs and the platform.arch report field.
// Test names are camelCase here; the Rust port uses snake_case. Library-level fdc
// twins live in BenchPathsTests. The five binary tests in
// FailureParityTests+FDCBench.swift and FailureParityTests+PlatformArch.swift are
// twins of fdc_bench_unwritable_out_exits_one,
// fdc_bench_reconciles_only_the_scratch_lattice_table and
// fdc_bench_report_names_exactly_the_shared_workloads in
// rust-bench/tests/integration/fdc_bench.rs, and of
// stress_test_report_arch_is_the_compile_target and
// catalog_bench_report_arch_is_the_compile_target in
// rust-bench/tests/integration/platform_arch.rs.
//
// This file declares the suite. Its tests are in the FailureParityTests+<behaviour>.swift
// extensions beside it, one per bench behaviour; the helpers they share are in
// BenchFailureSupport.swift.

import Testing

@Suite("Bench failure parity")
struct FailureParityTests {}
