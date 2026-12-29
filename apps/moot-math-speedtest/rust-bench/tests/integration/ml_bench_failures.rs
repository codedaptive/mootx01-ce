//! ml-bench failure paths: usage errors exit 2, an unwritable `--out` exits 1,
//! and a missing `--out` parent is created.

use crate::support::{
    assert_exit, assert_report_written, assert_stderr_contains, run, utf8, Scratch, ML_BENCH,
};

/// A flag that takes a value, given as the last argument, prints usage and exits 2.
#[test]
fn ml_bench_seed_as_last_argument_exits_with_usage() {
    let tmp = Scratch::new("ml_bench_seed_as_last_argument_exits_with_usage");
    let out_file = tmp.join("ml.json");
    let out = run(
        ML_BENCH,
        tmp.path(),
        &["--out", utf8(&out_file), "--seed"],
    );
    assert_exit(&out, 2);
    assert_stderr_contains(&out, "usage: ml-bench");
}

/// A flag that takes a value, given as the last argument, prints usage and exits 2.
#[test]
fn ml_bench_algorithm_as_last_argument_exits_with_usage() {
    let tmp = Scratch::new("ml_bench_algorithm_as_last_argument_exits_with_usage");
    let out_file = tmp.join("ml.json");
    let out = run(
        ML_BENCH,
        tmp.path(),
        &["--out", utf8(&out_file), "--algorithm"],
    );
    assert_exit(&out, 2);
    assert_stderr_contains(&out, "usage: ml-bench");
}

/// A flag that takes a value, given as the last argument, prints usage and exits 2.
#[test]
fn ml_bench_out_as_last_argument_exits_with_usage() {
    let tmp = Scratch::new("ml_bench_out_as_last_argument_exits_with_usage");
    let out_file = tmp.join("ml.json");
    let out = run(
        ML_BENCH,
        tmp.path(),
        &["--out", utf8(&out_file), "--out"],
    );
    assert_exit(&out, 2);
    assert_stderr_contains(&out, "usage: ml-bench");
}

/// An algorithm name outside the catalog exits 2, names it, and writes no report.
#[test]
fn ml_bench_unknown_algorithm_exits_with_usage() {
    let tmp = Scratch::new("ml_bench_unknown_algorithm_exits_with_usage");
    let out_file = tmp.join("ml.json");
    let out = run(
        ML_BENCH,
        tmp.path(),
        &["--algorithm", "no_such_algorithm", "--quick", "--out", utf8(&out_file)],
    );
    assert_exit(&out, 2);
    assert_stderr_contains(&out, "unknown algorithm: no_such_algorithm");
    assert_stderr_contains(&out, "usage: ml-bench");
    assert!(
        !out_file.exists(),
        "{} was written for an unknown algorithm",
        out_file.display()
    );
}

/// An `--out` file whose parent folders do not exist gets them created.
/// Uses `composite_distance` to keep the output-handling test inexpensive.
#[test]
fn ml_bench_creates_missing_out_parent() {
    let tmp = Scratch::new("ml_bench_creates_missing_out_parent");
    let out_file = tmp.join("a/b/ml.json");
    let out = run(
        ML_BENCH,
        tmp.path(),
        &["--algorithm", "composite_distance", "--quick", "--out", utf8(&out_file)],
    );
    assert_exit(&out, 0);
    assert_report_written(&out_file, &out);
}

/// An `--out` path that cannot be created exits 1, and stderr names that path.
/// Uses `composite_distance` to keep the output-handling test inexpensive.
#[test]
fn ml_bench_unwritable_out_exits_one() {
    let tmp = Scratch::new("ml_bench_unwritable_out_exits_one");
    tmp.write_blocker();
    let out_file = tmp.join("blocker/ml.json");
    let out = run(
        ML_BENCH,
        tmp.path(),
        &["--algorithm", "composite_distance", "--quick", "--out", utf8(&out_file)],
    );
    assert_exit(&out, 1);
    assert_stderr_contains(&out, utf8(&out_file));
}
