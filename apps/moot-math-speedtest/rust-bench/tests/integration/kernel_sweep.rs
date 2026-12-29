//! The default kernel sweep: stress-test and topk-bench run without `--kernel`
//! write exactly the registry's kernels.

use crate::support::{
    assert_default_kernels, assert_exit, run, utf8, Scratch, STRESS_TEST, TOPK_BENCH,
};

/// Runs stress-test with no `--kernel`, so the default sweep runs. The grid is kept
/// small: one op, quick timing, and `--out` pointing at a scratch `.json`. Quick
/// timing uses 50 ms windows for each batch size and mode.
#[test]
fn stress_test_default_kernels_are_scalar_and_simd() {
    let tmp = Scratch::new("stress_test_default_kernels_are_scalar_and_simd");
    let out_file = tmp.join("s.json");
    let out = run(
        STRESS_TEST,
        tmp.path(),
        &["--op", "hamming", "--quick", "--out", utf8(&out_file)],
    );
    assert_exit(&out, 0);
    assert_default_kernels(&out_file, &out);
}

/// Runs topk-bench with no `--kernel`, so the default sweep runs. `--n 256` and
/// `--k 1,4` make two cells per kernel, each about 50 ms of quick timing (10 ms
/// warmup, 40 ms measure).
#[test]
fn topk_bench_default_kernels_are_scalar_and_simd() {
    let tmp = Scratch::new("topk_bench_default_kernels_are_scalar_and_simd");
    let out_file = tmp.join("t.json");
    let out = run(
        TOPK_BENCH,
        tmp.path(),
        &["--quick", "--n", "256", "--k", "1,4", "--out", utf8(&out_file)],
    );
    assert_exit(&out, 0);
    assert_default_kernels(&out_file, &out);
}
