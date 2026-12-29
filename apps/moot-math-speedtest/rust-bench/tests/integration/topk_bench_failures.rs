//! topk-bench list-flag failures: a bad `--n` or `--k` list exits 2 and names
//! the list.

use crate::support::{assert_exit, assert_stderr_contains, run_topk, Scratch};

/// An empty element between commas in `--n` exits 2 and names the bad list.
#[test]
fn topk_bench_rejects_empty_n_element() {
    let tmp = Scratch::new("topk_bench_rejects_empty_n_element");
    let out = run_topk(&tmp, "--n", "1,,2");
    assert_exit(&out, 2);
    assert_stderr_contains(&out, "invalid --n list");
}

/// An empty `--n` value (no elements at all) exits 2 and names the bad list.
#[test]
fn topk_bench_rejects_empty_n_list() {
    let tmp = Scratch::new("topk_bench_rejects_empty_n_list");
    let out = run_topk(&tmp, "--n", "");
    assert_exit(&out, 2);
    assert_stderr_contains(&out, "invalid --n list");
}

/// A negative `--n` value is not a size and exits 2 with the bad list named.
#[test]
fn topk_bench_rejects_negative_n() {
    let tmp = Scratch::new("topk_bench_rejects_negative_n");
    let out = run_topk(&tmp, "--n", "-1");
    assert_exit(&out, 2);
    assert_stderr_contains(&out, "invalid --n list");
}

/// An empty element between commas in `--k` exits 2 and names the bad list.
#[test]
fn topk_bench_rejects_empty_k_element() {
    let tmp = Scratch::new("topk_bench_rejects_empty_k_element");
    let out = run_topk(&tmp, "--k", "1,,2");
    assert_exit(&out, 2);
    assert_stderr_contains(&out, "invalid --k list");
}

/// An empty `--k` value (no elements at all) exits 2 and names the bad list.
#[test]
fn topk_bench_rejects_empty_k_list() {
    let tmp = Scratch::new("topk_bench_rejects_empty_k_list");
    let out = run_topk(&tmp, "--k", "");
    assert_exit(&out, 2);
    assert_stderr_contains(&out, "invalid --k list");
}

/// A negative `--k` value is not a size and exits 2 with the bad list named.
#[test]
fn topk_bench_rejects_negative_k() {
    let tmp = Scratch::new("topk_bench_rejects_negative_k");
    let out = run_topk(&tmp, "--k", "-1");
    assert_exit(&out, 2);
    assert_stderr_contains(&out, "invalid --k list");
}
