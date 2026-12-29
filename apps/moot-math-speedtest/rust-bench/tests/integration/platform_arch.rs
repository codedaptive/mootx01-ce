//! The report's platform.arch field names the compile target, for stress-test
//! and catalog-bench.

use std::fs;

use crate::support::{
    assert_exit, assert_report_written, repo_vectors, run, utf8, Scratch, CATALOG_BENCH,
    EXPECTED_ARCH, PRIMITIVE, STRESS_TEST,
};

/// stress-test reports the compile target architecture.
#[test]
fn stress_test_report_arch_is_the_compile_target() {
    let tmp = Scratch::new("stress_test_report_arch_is_the_compile_target");
    let out_file = tmp.join("s.json");
    let out = run(STRESS_TEST, tmp.path(), &[
        "--op", "hamming", "--kernel", "scalar", "--quick", "--out", utf8(&out_file),
    ]);
    assert_exit(&out, 0);
    assert_report_written(&out_file, &out);
    let report: serde_json::Value = serde_json::from_slice(&fs::read(&out_file).unwrap()).unwrap();
    assert_eq!(report["platform"]["arch"].as_str(), Some(EXPECTED_ARCH));
}

/// catalog-bench reports the compile target architecture.
#[test]
fn catalog_bench_report_arch_is_the_compile_target() {
    let tmp = Scratch::new("catalog_bench_report_arch_is_the_compile_target");
    let out_file = tmp.join("c.json");
    let vectors = repo_vectors();
    let out = run(CATALOG_BENCH, tmp.path(), &[
        "--vectors", utf8(&vectors), "--primitive", PRIMITIVE, "--quick", "--out", utf8(&out_file),
    ]);
    assert_exit(&out, 0);
    assert_report_written(&out_file, &out);
    let report: serde_json::Value = serde_json::from_slice(&fs::read(&out_file).unwrap()).unwrap();
    assert_eq!(report["platform"]["arch"].as_str(), Some(EXPECTED_ARCH));
}
