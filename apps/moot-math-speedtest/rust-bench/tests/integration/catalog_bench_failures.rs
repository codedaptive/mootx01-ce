//! catalog-bench failure paths: a missing, unreadable or non-conforming vector
//! file exits 1 with no report, an unwritable `--out` exits 1, and a missing
//! `--out` parent is created.
//!
//! Over 150 lines: these five tests are one behaviour (catalog-bench's failure
//! paths), and a test file is split by behaviour only past 300 lines.

use std::fs;

use crate::support::{
    assert_exit, assert_report_written, assert_stderr_contains, repo_vectors, run, stderr_of,
    utf8, Scratch, CATALOG_BENCH, PRIMITIVE,
};

/// A vector folder with no file for the primitive exits 1, stderr names the
/// missing `<primitive>.json`, and no report is written.
#[test]
fn catalog_bench_missing_vector_file_exits_one() {
    let tmp = Scratch::new("catalog_bench_missing_vector_file_exits_one");
    let vectors = tmp.join("empty");
    fs::create_dir_all(&vectors).expect("create empty vector folder");
    let out_file = tmp.join("c.json");
    let out = run(
        CATALOG_BENCH,
        tmp.path(),
        &[
            "--vectors",
            utf8(&vectors),
            "--primitive",
            PRIMITIVE,
            "--quick",
            "--out",
            utf8(&out_file),
        ],
    );
    assert_exit(&out, 1);
    assert_stderr_contains(&out, &format!("{PRIMITIVE}.json"));
    assert!(
        !out_file.exists(),
        "{} was written without a vector file",
        out_file.display()
    );
}

/// A vector file that is not JSON exits 1, stderr names `<primitive>.json`, and
/// no report is written.
#[test]
fn catalog_bench_unreadable_vector_file_exits_one() {
    let tmp = Scratch::new("catalog_bench_unreadable_vector_file_exits_one");
    let vectors = tmp.join("v");
    fs::create_dir_all(&vectors).expect("create vector folder");
    fs::write(vectors.join(format!("{PRIMITIVE}.json")), "not json")
        .expect("write unreadable vector file");
    let out_file = tmp.join("c.json");
    let out = run(
        CATALOG_BENCH,
        tmp.path(),
        &[
            "--vectors",
            utf8(&vectors),
            "--primitive",
            PRIMITIVE,
            "--quick",
            "--out",
            utf8(&out_file),
        ],
    );
    assert_exit(&out, 1);
    assert_stderr_contains(&out, &format!("{PRIMITIVE}.json"));
    assert!(
        !out_file.exists(),
        "{} was written from an unreadable vector file",
        out_file.display()
    );
}

/// A readable vector file with an incorrect expected result fails conformance,
/// exits 1, reports the primitive rather than a read error, and writes no report.
#[test]
fn catalog_bench_conformance_failure_exits_one() {
    let tmp = Scratch::new("catalog_bench_conformance_failure_exits_one");
    let vectors = tmp.join("v");
    fs::create_dir_all(&vectors).expect("create vector folder");
    let text = fs::read_to_string(repo_vectors().join(format!("{PRIMITIVE}.json")))
        .expect("read canonical vector file");
    let changed = text.replacen(
        "\"result\": \"0x00a0483c8000002c520092c44504a2080801008f45010d0337462141801099c0\"",
        "\"result\": \"0x00a0483c8000002c520092c44504a2080801008f45010d0337462141801099c1\"",
        1,
    );
    assert_ne!(text, changed, "canonical expected result was not replaced");
    fs::write(vectors.join(format!("{PRIMITIVE}.json")), changed)
        .expect("write altered vector file");
    let out_file = tmp.join("c.json");
    let out = run(
        CATALOG_BENCH,
        tmp.path(),
        &[
            "--vectors",
            utf8(&vectors),
            "--primitive",
            PRIMITIVE,
            "--quick",
            "--out",
            utf8(&out_file),
        ],
    );
    assert_exit(&out, 1);
    assert_stderr_contains(&out, &format!("conformance prerequisite failed for {PRIMITIVE}"));
    let err = stderr_of(&out);
    assert!(
        !err.contains("cannot read"),
        "vector file was unreadable; stderr:\n{err}"
    );
    assert!(
        !out_file.exists(),
        "{} was written after conformance failed",
        out_file.display()
    );
}

/// An `--out` file whose parent folders do not exist gets them created. The
/// vectors are the repo's own, so the run reaches the write.
#[test]
fn catalog_bench_creates_missing_out_parent() {
    let tmp = Scratch::new("catalog_bench_creates_missing_out_parent");
    let vectors = repo_vectors();
    let out_file = tmp.join("a/b/c.json");
    let out = run(
        CATALOG_BENCH,
        tmp.path(),
        &[
            "--vectors",
            utf8(&vectors),
            "--primitive",
            PRIMITIVE,
            "--quick",
            "--out",
            utf8(&out_file),
        ],
    );
    assert_exit(&out, 0);
    assert_report_written(&out_file, &out);
}

/// An `--out` path that cannot be created exits 1, and stderr names that path.
/// The vectors are the repo's own, so the only failure is the write.
#[test]
fn catalog_bench_unwritable_out_exits_one() {
    let tmp = Scratch::new("catalog_bench_unwritable_out_exits_one");
    tmp.write_blocker();
    let vectors = repo_vectors();
    let out_file = tmp.join("blocker/c.json");
    let out = run(
        CATALOG_BENCH,
        tmp.path(),
        &[
            "--vectors",
            utf8(&vectors),
            "--primitive",
            PRIMITIVE,
            "--quick",
            "--out",
            utf8(&out_file),
        ],
    );
    assert_exit(&out, 1);
    assert_stderr_contains(&out, utf8(&out_file));
}
