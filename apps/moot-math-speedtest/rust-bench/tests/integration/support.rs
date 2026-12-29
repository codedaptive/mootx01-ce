//! The shared setup of the integration tests: the bench executables, the
//! scratch folder, the child-process runner and the assertions the test modules
//! share. It is the folder's one support module, so it holds every helper the
//! test modules call and runs past 150 lines; the tests themselves stay in the
//! behaviour modules beside it.

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Output};

use harness::kernel_registry;
use substrate_kernel::kernel::{KernelKind, PortableKernel};

pub(crate) const ML_BENCH: &str = env!("CARGO_BIN_EXE_ml-bench");
pub(crate) const TOPK_BENCH: &str = env!("CARGO_BIN_EXE_topk-bench");
pub(crate) const CATALOG_BENCH: &str = env!("CARGO_BIN_EXE_catalog-bench");
pub(crate) const STRESS_TEST: &str = env!("CARGO_BIN_EXE_stress-test");
pub(crate) const FDC_BENCH: &str = env!("CARGO_BIN_EXE_fdc-bench");

/// The primitive the catalog-bench tests time. `bitwise` is registered in both
/// harness ports, and its vector file is small (32 cases).
pub(crate) const PRIMITIVE: &str = "bitwise";

/// A scratch folder unique to one test, under `std::env::temp_dir()`, named by
/// the process id and the test name. It is removed on drop. Drop also runs
/// while a failing assertion unwinds, so a failed test still cleans up.
pub(crate) struct Scratch {
    path: PathBuf,
}

impl Scratch {
    /// Creates an empty folder for `test`. A leftover folder with the same name
    /// (a previous run that reused this process id) is removed first.
    pub(crate) fn new(test: &str) -> Scratch {
        let path = env::temp_dir().join(format!(
            "moot-bench-failure-parity-{}-{}",
            process::id(),
            test
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap_or_else(|e| panic!("create {}: {e}", path.display()));
        Scratch { path }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// A path inside the folder. `rel` uses `/` separators.
    pub(crate) fn join(&self, rel: &str) -> PathBuf {
        self.path.join(rel)
    }

    /// Writes a regular file named `blocker`. A path that runs through it as if
    /// it were a folder cannot be created.
    pub(crate) fn write_blocker(&self) {
        let p = self.join("blocker");
        fs::write(&p, b"a regular file, not a folder")
            .unwrap_or_else(|e| panic!("write {}: {e}", p.display()));
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// Runs `program` with `args`, the working directory set to `cwd`, and captures
/// stdout and stderr.
pub(crate) fn run(program: &str, cwd: &Path, args: &[&str]) -> Output {
    Command::new(program)
        .current_dir(cwd)
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("spawn {program}: {e}"))
}

/// Isolates the FDC pool and writable word-class table from the user's real table.
pub(crate) fn run_fdc(tmp: &Scratch, args: &[&str]) -> Output {
    Command::new(FDC_BENCH)
        .current_dir(tmp.path())
        .env("LATTICE_POOL_DIR", tmp.join("lattice/pool"))
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("spawn {FDC_BENCH}: {e}"))
}

/// A path as the `&str` that argv takes. Scratch and repo paths are UTF-8.
pub(crate) fn utf8(p: &Path) -> &str {
    p.to_str()
        .unwrap_or_else(|| panic!("path is not UTF-8: {}", p.display()))
}

pub(crate) fn stderr_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// Asserts the exit code is exactly `code`. `status.code()` is `None` when a
/// signal killed the process, and a panic exits 101, so an exact match rules
/// out both kinds of crash. The failure message carries stderr.
pub(crate) fn assert_exit(out: &Output, code: i32) {
    assert_eq!(
        out.status.code(),
        Some(code),
        "stderr:\n{}",
        stderr_of(out)
    );
}

pub(crate) fn assert_stderr_contains(out: &Output, needle: &str) {
    let err = stderr_of(out);
    assert!(
        err.contains(needle),
        "stderr does not contain {needle:?}; stderr:\n{err}"
    );
}

/// Asserts the report file exists after a successful run.
pub(crate) fn assert_report_written(out_file: &Path, out: &Output) {
    assert!(
        out_file.is_file(),
        "{} was not written; stderr:\n{}",
        out_file.display(),
        stderr_of(out)
    );
}

/// The conformance vector folder that catalog-bench reads. It is resolved from
/// `CARGO_MANIFEST_DIR`, so the path does not depend on where cargo runs the
/// test. `rust-bench/` sits three folders below the repo root.
pub(crate) fn repo_vectors() -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../docs/validation/substrate_math_performance/test-harness/vectors");
    fs::canonicalize(&dir).unwrap_or_else(|e| panic!("vectors {}: {e}", dir.display()))
}

/// Runs topk-bench with one list flag set to `value`, the scalar kernel, quick
/// timing, and `--out` pointing at `t.json` in `tmp`. The list parsers reject
/// the value during argument parsing, before any timing starts.
pub(crate) fn run_topk(tmp: &Scratch, flag: &str, value: &str) -> Output {
    let out_file = tmp.join("t.json");
    run(
        TOPK_BENCH,
        tmp.path(),
        &["--quick", "--kernel", "scalar", flag, value, "--out", utf8(&out_file)],
    )
}

// ── platform.arch ─────────────────────────────────────────────────────────

#[cfg(target_arch = "aarch64")]
pub(crate) const EXPECTED_ARCH: &str = "aarch64";
#[cfg(target_arch = "x86_64")]
pub(crate) const EXPECTED_ARCH: &str = "x86_64";

// ── default kernel sweep ──────────────────────────────────────────────────

/// The kernel names this build sweeps by default, as `kernel_registry::available()`
/// reports them. The test compares against this list rather than a fixed pair,
/// so a build without `simd-nightly` (which registers only `scalar`) also passes.
fn registry_kernel_names() -> BTreeSet<String> {
    kernel_registry::available()
        .into_iter()
        .map(|k| kernel_registry::name(k).to_string())
        .collect()
}

/// The `kernel` key of every row in a bench report's `measurements` array.
pub(crate) fn report_kernel_names(report: &Path) -> BTreeSet<String> {
    let text = fs::read_to_string(report)
        .unwrap_or_else(|e| panic!("read {}: {e}", report.display()));
    let json: serde_json::Value = serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("parse {}: {e}", report.display()));
    json["measurements"]
        .as_array()
        .unwrap_or_else(|| panic!("no measurements array in {}", report.display()))
        .iter()
        .map(|row| {
            row["kernel"]
                .as_str()
                .unwrap_or_else(|| panic!("row without a kernel key in {}", report.display()))
                .to_string()
        })
        .collect()
}

/// Asserts the report holds exactly the registry's kernels, and that every one is
/// `scalar` or `simd`. The subset check keeps a future kernel name from entering
/// the default sweep unnoticed.
pub(crate) fn assert_default_kernels(report: &Path, out: &Output) {
    assert_report_written(report, out);
    let found = report_kernel_names(report);
    let expected = registry_kernel_names();
    assert_eq!(
        found, expected,
        "kernel keys in {} differ from kernel_registry::available()",
        report.display()
    );
    let allowed: BTreeSet<String> = ["scalar", "simd"].iter().map(|s| s.to_string()).collect();
    assert!(
        found.is_subset(&allowed),
        "default kernels {found:?} are not a subset of {allowed:?}"
    );
}

// ── --kernel avx512 (SPEC § 5 B-3) ────────────────────────────────────────

/// The stderr line stress-test prints when `--kernel avx512` meets an op outside
/// the Hamming family. `op` is the `--op` name. The two-space indent matches the
/// dispatcher skip line.
fn avx512_op_skip_line(op: &str) -> String {
    format!(
        "  skipping avx512 for {op} (the avx512 kernel accelerates only Hamming ops; \
         this op would time scalar code)"
    )
}

/// The text only the op skip line carries, for asserting that line is absent.
const AVX512_OP_SKIP_REASON: &str = "the avx512 kernel accelerates only Hamming ops";

/// The kind `PortableKernel::of_kind(KernelKind::Avx512)` returns in this build on
/// this CPU, the same call the bins make. It is `avx512` only on an x86_64 CPU
/// that reports avx512f and avx512vpopcntdq, and `scalar` everywhere else. The
/// Hamming tests branch on it rather than on a fixed host.
pub(crate) fn avx512_dispatch_kind() -> KernelKind {
    PortableKernel::of_kind(KernelKind::Avx512).kind()
}

/// Asserts the kernel keys of `report` are those a Hamming-family run under
/// `--kernel avx512` must write here, given the dispatch kind: one `avx512` key
/// when the dispatcher returned the avx512 kernel, otherwise no row at all and
/// `dispatcher_skip_line` (the existing skip line for a mismatched kind) on
/// stderr. Either way the op skip reason is absent, because the op is Hamming.
pub(crate) fn assert_avx512_hamming_follows_dispatcher(
    out: &Output,
    report: &Path,
    dispatcher_skip_line: &str,
) {
    assert_exit(out, 0);
    assert_report_written(report, out);
    let err = stderr_of(out);
    assert!(
        !err.contains(AVX512_OP_SKIP_REASON),
        "a Hamming op was skipped as non-Hamming; stderr:\n{err}"
    );
    let kind = avx512_dispatch_kind();
    // AVX-512 is x86_64-only: on any other architecture of_kind(Avx512) returns
    // the scalar kernel, so only the skip branch below can run on this host.
    #[cfg(not(target_arch = "x86_64"))]
    assert_ne!(kind, KernelKind::Avx512, "of_kind(Avx512) returned avx512 off x86_64");
    let kernels = report_kernel_names(report);
    if kind == KernelKind::Avx512 {
        let expected: BTreeSet<String> = ["avx512".to_string()].into_iter().collect();
        assert_eq!(kernels, expected, "avx512 dispatched but the report holds {kernels:?}");
    } else {
        assert!(
            kernels.is_empty(),
            "dispatcher returned {} but the report holds {kernels:?}",
            kind.as_str()
        );
        assert_stderr_contains(out, dispatcher_skip_line);
    }
}

/// Runs stress-test with `--kernel avx512` on the one op `op` (its `--op` name),
/// quick timing, and `--out` pointing at `s.json` in `tmp`.
pub(crate) fn run_stress_avx512(tmp: &Scratch, op: &str) -> (Output, PathBuf) {
    let out_file = tmp.join("s.json");
    let out = run(
        STRESS_TEST,
        tmp.path(),
        &["--op", op, "--kernel", "avx512", "--quick", "--out", utf8(&out_file)],
    );
    (out, out_file)
}

/// Asserts a stress-test op outside the Hamming family was skipped under
/// `--kernel avx512` for the op reason: exit 0, the op skip line on stderr, no
/// measurement started, and a report with no row, since avx512 was the only
/// kernel requested. The dispatcher skip line must be absent: the op check runs
/// before the kind check, so the op reason is the one printed on every host.
pub(crate) fn assert_avx512_op_skipped(out: &Output, report: &Path, op: &str) {
    assert_exit(out, 0);
    assert_stderr_contains(out, &avx512_op_skip_line(op));
    let err = stderr_of(out);
    assert!(
        !err.contains("dispatcher returned"),
        "the dispatcher skip line printed instead of the op reason; stderr:\n{err}"
    );
    assert!(
        !err.contains("kernel=avx512"),
        "an avx512 measurement started; stderr:\n{err}"
    );
    assert_report_written(report, out);
    let kernels = report_kernel_names(report);
    assert!(kernels.is_empty(), "--kernel avx512 --op {op} wrote rows for {kernels:?}");
}
