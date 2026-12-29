// codechi:test zit
//! The remembered-refusal and pre-load path-order contracts need no installed runtime.
//! Each test re-runs in its own child because `STATE` is process-wide and cannot
//! be reset. Two text files stand in for libraries `ort` cannot load: the first
//! refusal reports its canonical path, and a request for the second reports the
//! same first path. The path-order test uses relative paths and does not load them.

use std::path::{Path, PathBuf};

use onnx_runtime_lib::{configure_library_path, initialize, loaded_library_path, OnnxRuntimeError};

const REFUSAL_TEST_CHILD: &str = "ONNX_RUNTIME_LIB_REFUSAL_TEST_CHILD";

#[test]
fn a_failed_load_is_remembered_and_later_requests_report_the_first_path() {
    if std::env::var_os(REFUSAL_TEST_CHILD).is_none() {
        let module = module_path!().split_once("::").expect("test module path").1;
        let name = format!("{module}::a_failed_load_is_remembered_and_later_requests_report_the_first_path");
        let output = std::process::Command::new(std::env::current_exe().expect("test binary path"))
            .args([name.as_str(), "--exact", "--test-threads=1", "--nocapture"])
            .env(REFUSAL_TEST_CHILD, "1")
            .output()
            .expect("the child test process must start");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        // An `--exact` name that matches no test runs 0 tests and still exits 0, so require a passed test.
        assert!(
            output.status.success() && stdout.contains("test result: ok. 1 passed"),
            "child test `{name}` must run and pass ({})\n--- child stdout ---\n{stdout}\n--- child stderr ---\n{stderr}",
            output.status
        );
        eprint!("{stderr}");
        return;
    }
    // The pid keeps the directory unique per run; a leftover from a crashed run
    // with the same pid is removed first so the files written here are the only ones.
    let root = std::env::temp_dir().join(format!("onnx-runtime-lib-refusal-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let first: PathBuf = root.join("a").join("libonnxruntime.dylib");
    let second: PathBuf = root.join("b").join("libonnxruntime.dylib");
    for path in [&first, &second] {
        std::fs::create_dir_all(path.parent().expect("file has a parent directory"))
            .expect("create the temp library directory");
        std::fs::write(path, "not a library").expect("write the text stand-in library");
    }
    let first_canonical = first.canonicalize().expect("first stand-in exists");

    // Results are collected before any assertion so the temp directory is removed
    // even when an assertion fails.
    let first_result = initialize(Some(&first));
    let second_result = initialize(Some(&second));
    let relative_result = initialize(Some(Path::new("relative/libonnxruntime.dylib")));
    let loaded = loaded_library_path();
    let _ = std::fs::remove_dir_all(&root);

    assert_eq!(first_result, Err(OnnxRuntimeError::LoadFailed(first_canonical.clone())));
    assert_eq!(second_result, Err(OnnxRuntimeError::LoadFailed(first_canonical)));
    // The path checks still decide before the remembered refusal.
    assert_eq!(
        relative_result,
        Err(OnnxRuntimeError::LibraryNotFound(PathBuf::from("relative/libonnxruntime.dylib")))
    );
    assert_eq!(loaded, None);
}

fn run_child(test: &str, variable: Option<&str>) {
    let module = module_path!().split_once("::").expect("test module path").1;
    let name = format!("{module}::{test}");
    let mut command = std::process::Command::new(std::env::current_exe().expect("test binary path"));
    command.args([name.as_str(), "--exact", "--test-threads=1", "--nocapture"]);
    command.env(REFUSAL_TEST_CHILD, "1");
    // Set or remove the inherited value so each test controls its environment;
    // for example, `make test-onnx-live` sets ORT_DYLIB_PATH in the parent.
    match variable {
        Some(path) => { command.env("ORT_DYLIB_PATH", path); }
        None => { command.env_remove("ORT_DYLIB_PATH"); }
    }
    let output = command.output().expect("the child test process must start");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && stdout.contains("test result: ok. 1 passed"),
        "child test `{name}` must run and pass ({})\n--- child stdout ---\n{stdout}\n--- child stderr ---\n{stderr}",
        output.status
    );
    eprint!("{stderr}");
}

#[test]
fn no_path_anywhere_is_no_library_path() {
    if std::env::var_os(REFUSAL_TEST_CHILD).is_none() {
        run_child("no_path_anywhere_is_no_library_path", None);
        run_child("no_path_anywhere_is_no_library_path", Some(""));
        return;
    }
    assert_eq!(initialize(None), Err(OnnxRuntimeError::NoLibraryPath));
    assert_eq!(loaded_library_path(), None);
}

#[test]
fn the_argument_then_the_configured_path_then_the_variable_decide() {
    if std::env::var_os(REFUSAL_TEST_CHILD).is_none() {
        run_child(
            "the_argument_then_the_configured_path_then_the_variable_decide",
            Some("relative/variable/libonnxruntime.dylib"),
        );
        return;
    }
    assert_eq!(
        initialize(None),
        Err(OnnxRuntimeError::LibraryNotFound(PathBuf::from("relative/variable/libonnxruntime.dylib")))
    );
    configure_library_path("relative/configured/libonnxruntime.dylib");
    assert_eq!(loaded_library_path(), None);
    assert_eq!(
        initialize(None),
        Err(OnnxRuntimeError::LibraryNotFound(PathBuf::from("relative/configured/libonnxruntime.dylib")))
    );
    assert_eq!(
        initialize(Some(Path::new("relative/argument/libonnxruntime.dylib"))),
        Err(OnnxRuntimeError::LibraryNotFound(PathBuf::from("relative/argument/libonnxruntime.dylib")))
    );
}

#[test]
fn an_empty_configured_path_is_library_not_found() {
    if std::env::var_os(REFUSAL_TEST_CHILD).is_none() {
        run_child("an_empty_configured_path_is_library_not_found", None);
        return;
    }
    configure_library_path("");
    assert_eq!(initialize(None), Err(OnnxRuntimeError::LibraryNotFound(PathBuf::new())));
    assert_eq!(loaded_library_path(), None);
}
