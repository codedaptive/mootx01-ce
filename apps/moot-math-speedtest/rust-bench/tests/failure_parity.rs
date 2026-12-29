// codechi:test zit
//! Library-level parity checks for the Rust bench crate. None starts a child
//! process or touches the filesystem.
//!
//! The fdc write tests call `write_report` (src/write_report.rs) with a stub
//! writer: one pins the exit-1 mapping and diagnostic of a failed write, the
//! other that a successful write hands the path and contents to the writer
//! unchanged. The workload test pins the fdc `code` workload literal
//! (`fdc_workloads`, src/fdc_workloads.rs) that both ports must share. In a
//! `simd-nightly` build, one more test checks that the kernel registry holds the
//! SIMD kernel.
//!
//! The fdc tests have camelCase twins in the Swift BenchPathsTests suite:
//! fdcBenchWriteFailureExitsOne and fdcBenchWriteReportPassesContentsThrough in
//! ReportWriteTests.swift, and fdcCodeWorkloadMatchesAcrossPorts in
//! FDCWorkloadsTests.swift; keep the two lists in step. The bench binaries'
//! child-process and real-file tests are in `tests/integration/` (the fdc ones
//! in `tests/integration/fdc_bench.rs`).

#[cfg(feature = "simd-nightly")]
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[cfg(feature = "simd-nightly")]
use harness::kernel_registry;
use moot_math_speedtest::WriteFailure;

// ── fdc-bench ─────────────────────────────────────────────────────────────

/// A failed write maps to exit 1 with the full diagnostic. The writer is a stub
/// that fails, so no filesystem is touched.
#[test]
fn fdc_bench_write_failure_exits_one() {
    assert_eq!(
        moot_math_speedtest::write_report(
            "fdc-bench",
            Path::new("/r/f.json"),
            "{}\n",
            |_, _| Err(std::io::Error::other("denied")),
        ),
        Err(WriteFailure {
            exit_code: 1,
            message: "fdc-bench: cannot write /r/f.json: denied".into(),
        })
    );
}

/// A successful write returns `Ok(())` and hands the path and contents to the
/// writer once, unchanged. The writer only records its calls.
#[test]
fn fdc_bench_write_report_passes_contents_through() {
    let mut calls: Vec<(PathBuf, String)> = Vec::new();
    assert_eq!(
        moot_math_speedtest::write_report(
            "fdc-bench",
            Path::new("/r/f.json"),
            "{}\n",
            |out, contents| {
                calls.push((out.to_path_buf(), contents.to_string()));
                Ok(())
            },
        ),
        Ok(())
    );
    assert_eq!(calls, vec![(PathBuf::from("/r/f.json"), "{}\n".to_string())]);
}

// ── kernel registry ───────────────────────────────────────────────────────

/// The kernel names this build registers, as `kernel_registry::available()`
/// reports them. Only the `simd-nightly` test below reads it, so it is compiled
/// only in that build.
#[cfg(feature = "simd-nightly")]
fn registry_kernel_names() -> BTreeSet<String> {
    kernel_registry::available()
        .into_iter()
        .map(|k| kernel_registry::name(k).to_string())
        .collect()
}

/// Runs only in a `simd-nightly` build, which `make test-one` enables via
/// the crate's moot-test test-features. Its presence in a run shows that the
/// SIMD kernel was compiled in.
#[cfg(feature = "simd-nightly")]
#[test]
fn simd_nightly_build_registers_simd_kernel() {
    let names = registry_kernel_names();
    assert!(names.contains("simd"));
    assert!(names.contains("scalar"));
}

/// The fdc `code` workload string, as both ports must spell it.
const FDC_CODE_WORKLOAD: &str = "fn hamming(a: u64, b: u64) -> u32 { (a ^ b).count_ones() }";

/// The Swift twin in BenchPathsTests/FDCWorkloadsTests.swift,
/// `fdcCodeWorkloadMatchesAcrossPorts`, asserts the same literal, pinning both
/// ports to the same text.
#[test]
fn fdc_code_workload_matches_across_ports() {
    let workloads = moot_math_speedtest::fdc_workloads();
    let names: Vec<&str> = workloads.iter().map(|(name, _)| *name).collect();
    assert_eq!(
        names,
        ["short_resolved", "medium_resolved", "long_mixed", "unresolved", "code"]
    );
    let code: Vec<&String> = workloads.iter()
        .filter(|(name, _)| *name == "code")
        .map(|(_, text)| text)
        .collect();
    assert_eq!(code.len(), 1);
    assert_eq!(code[0], FDC_CODE_WORKLOAD);
}
