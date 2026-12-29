//! The owner contract against a real library. It is `#[ignore]`d by default
//! because it needs an installed ONNX Runtime: run it with `ORT_DYLIB_PATH` set
//! to that library and `CARGO_TEST_ARGS="-- --ignored --nocapture"` through
//! `make test-one`. `--nocapture` shows the canonical path it loaded.
//! This module belongs to the crate's one integration-test program, `main`.
//! The parent re-runs this exact test in a child with `--include-ignored`, so
//! a parent selected with `--ignored` reaches the body. The child's process-wide
//! `STATE` cannot be reset, so no other runtime test runs in that process.
//! When it runs, the first initialization loads the library, the same path
//! again succeeds, `initialize(None)` after the first load still reports that
//! library (even when another file is configured), another existing file is
//! refused as `AlreadyLoadedFrom`, and the loaded path is readable. A missing
//! variable or a variable that names no file fails the test rather than passing it.

use std::path::{Path, PathBuf};

use onnx_runtime_lib::{configure_library_path, initialize, loaded_library_path, OnnxRuntimeError};

const OWNER_TEST_CHILD: &str = "ONNX_RUNTIME_LIB_OWNER_TEST_CHILD";

#[test]
#[ignore = "needs ORT_DYLIB_PATH naming an installed ONNX Runtime"]
fn one_library_per_process_same_path_again_is_success_other_path_is_refused() {
    if std::env::var_os(OWNER_TEST_CHILD).is_none() {
        let module = module_path!().split_once("::").expect("test module path").1;
        let name = format!("{module}::one_library_per_process_same_path_again_is_success_other_path_is_refused");
        let output = std::process::Command::new(std::env::current_exe().expect("test binary path"))
            .args([name.as_str(), "--exact", "--test-threads=1", "--nocapture", "--include-ignored"])
            .env(OWNER_TEST_CHILD, "1")
            .output()
            .expect("the child test process must start");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        // An ignored test exits successfully, so require a passed test, not just exit 0.
        assert!(
            output.status.success() && stdout.contains("test result: ok. 1 passed"),
            "child test `{name}` must run and pass ({})\n--- child stdout ---\n{stdout}\n--- child stderr ---\n{stderr}",
            output.status
        );
        eprint!("{stderr}");
        return;
    }
    let library = std::env::var_os("ORT_DYLIB_PATH")
        .map(PathBuf::from)
        .expect("ORT_DYLIB_PATH must name an installed ONNX Runtime library");
    assert!(library.is_file(), "ORT_DYLIB_PATH names no file: {}", library.display());
    let first = initialize(Some(&library)).expect("the installed runtime loads");
    eprintln!("owner_tests: ONNX Runtime loaded from {}", first.display());
    assert_eq!(loaded_library_path(), Some(first.clone()));
    // The test binary exists but is not the loaded runtime. Once a library is
    // loaded, `initialize(None)` reports that library and ignores the configured
    // path, so the configured file must not change the answer.
    let other = std::env::current_exe().expect("test binary path");
    configure_library_path(&other);
    assert_eq!(initialize(None), Ok(first.clone()));
    // With the library configured, `initialize(None)` still returns the recorded
    // path: once a runtime is loaded, the `None` call returns it without reading
    // the configured path. Only the explicit `Some` leg canonicalizes its argument
    // and compares it with the loaded path, and this one succeeds because the same
    // library canonicalizes to it.
    configure_library_path(&library);
    assert_eq!(initialize(None), Ok(first.clone()));
    assert_eq!(initialize(Some(&library)), Ok(first.clone()));
    // The test binary exists but is not the loaded runtime, so it must be refused.
    match initialize(Some(Path::new(&other))) {
        Err(OnnxRuntimeError::AlreadyLoadedFrom { loaded, requested }) => {
            assert_eq!(loaded, first);
            assert_eq!(requested, other.canonicalize().unwrap());
        }
        result => panic!("expected AlreadyLoadedFrom, got {result:?}"),
    }
}
