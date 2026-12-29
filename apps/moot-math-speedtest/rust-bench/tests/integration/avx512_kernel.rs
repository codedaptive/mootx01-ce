//! What `--kernel avx512` writes for each stress-test op and topk-bench metric
//! (SPEC § 5 B-3).

use std::collections::BTreeSet;

use crate::support::{
    assert_avx512_hamming_follows_dispatcher, assert_avx512_op_skipped, assert_exit,
    assert_report_written, avx512_dispatch_kind, report_kernel_names, run, run_stress_avx512,
    stderr_of, utf8, Scratch, TOPK_BENCH,
};

/// `stress-test --kernel avx512 --op simhash` writes no avx512 cell: the avx512
/// kernel's `simhash_block` is scalar code. The skip comes before any timing.
#[test]
fn stress_test_avx512_simhash_writes_no_avx512_cell() {
    let tmp = Scratch::new("stress_test_avx512_simhash_writes_no_avx512_cell");
    let (out, report) = run_stress_avx512(&tmp, "simhash");
    assert_avx512_op_skipped(&out, &report, "simhash");
}

/// `stress-test --kernel avx512 --op or_reduce` writes no avx512 cell: the avx512
/// kernel's `or_reduce_256` is scalar code. No timing runs, as above.
#[test]
fn stress_test_avx512_or_reduce_writes_no_avx512_cell() {
    let tmp = Scratch::new("stress_test_avx512_or_reduce_writes_no_avx512_cell");
    let (out, report) = run_stress_avx512(&tmp, "or_reduce");
    assert_avx512_op_skipped(&out, &report, "or_reduce");
}

/// `stress-test --kernel avx512 --op hamming` is a Hamming op, so the op rule lets
/// it through and the dispatcher decides: an avx512 cell set where
/// `of_kind(Avx512)` returns the avx512 kernel, the mismatched-kind skip line
/// elsewhere. Where the cells run they use 9 batch sizes x 2 modes x 50 ms of
/// quick timing windows; where they are skipped nothing is timed.
#[test]
fn stress_test_avx512_hamming_cell_follows_dispatcher() {
    let tmp = Scratch::new("stress_test_avx512_hamming_cell_follows_dispatcher");
    let (out, report) = run_stress_avx512(&tmp, "hamming");
    let skip_line = format!(
        "  skipping avx512 (avx512 requested but dispatcher returned {})",
        avx512_dispatch_kind().as_str()
    );
    assert_avx512_hamming_follows_dispatcher(&out, &report, &skip_line);
}

/// `topk-bench --kernel avx512` with the default metric, hamming: `hamming_top_k`
/// is a Hamming op, so the dispatcher decides, as for stress-test. `--n 256 --k 1`
/// and quick timing make at most one 50 ms cell.
#[test]
fn topk_bench_avx512_hamming_cell_follows_dispatcher() {
    let tmp = Scratch::new("topk_bench_avx512_hamming_cell_follows_dispatcher");
    let report = tmp.join("t.json");
    let out = run(
        TOPK_BENCH,
        tmp.path(),
        &[
            "--metric", "hamming", "--quick", "--kernel", "avx512", "--n", "256", "--k", "1",
            "--out", utf8(&report),
        ],
    );
    let skip_line = format!(
        "  skipping avx512 (dispatcher returned {})",
        avx512_dispatch_kind().as_str()
    );
    assert_avx512_hamming_follows_dispatcher(&out, &report, &skip_line);
}

/// `topk-bench --metric jaccard --kernel avx512` writes no avx512 cell. Jaccard has
/// no kernel op: the metric ignores `--kernel`, runs one scalar brute-force pass
/// and labels its rows `scalar`, so no avx512 skip line is printed either.
/// `--n 256 --k 1` and quick timing make one 50 ms cell.
#[test]
fn topk_bench_avx512_jaccard_writes_no_avx512_cell() {
    let tmp = Scratch::new("topk_bench_avx512_jaccard_writes_no_avx512_cell");
    let report = tmp.join("t.json");
    let out = run(
        TOPK_BENCH,
        tmp.path(),
        &[
            "--metric", "jaccard", "--quick", "--kernel", "avx512", "--n", "256", "--k", "1",
            "--out", utf8(&report),
        ],
    );
    assert_exit(&out, 0);
    assert_report_written(&report, &out);
    let err = stderr_of(&out);
    assert!(
        !err.contains("skipping avx512"),
        "--metric jaccard printed an avx512 skip line; stderr:\n{err}"
    );
    let kernels = report_kernel_names(&report);
    let expected: BTreeSet<String> = ["scalar".to_string()].into_iter().collect();
    assert_eq!(kernels, expected, "--metric jaccard --kernel avx512 wrote {kernels:?}");
}
