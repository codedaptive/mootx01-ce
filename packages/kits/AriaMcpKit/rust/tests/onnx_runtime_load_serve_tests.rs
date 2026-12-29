// codechi:test rit
//! The serve configures the process ONNX Runtime from `ort_library`, with
//! recall compression disabled and `ORT_DYLIB_PATH` unset.
//!
//! Gates R-140 G-1 (a) at the serve entry: `aria_mcp::runtime::run`, which is
//! `run_mounted` with no mounts, serves a transient SQLite estate over stdio.
//! A transient estate's settings directory is its own directory, and its
//! `config.json` disables recall compression and names an `ort_library` that is
//! not on disk. The stdio path starts no estate host, so only the serve's own
//! configure step can name that library. After `run` returns, the process's
//! `onnx_runtime_lib::initialize(None)` must refuse exactly that path as
//! `LibraryNotFound`. Without the step, with `ORT_DYLIB_PATH` unset, the request
//! reports `NoLibraryPath`, which is the failure this test exists to show.
//!
//! The test asserts the configured path after `run` returns. It does not
//! observe whether the step ran before or after the estate opened: no span
//! encoder is provisioned in the scratch estate, so the open loads no runtime.
//! The unit test `serve_records_the_onnx_runtime_path_before_it_opens_the_default_estate`
//! in `src/runtime.rs` checks that order in the helper using injected callbacks.
//!
//! `run` reads the process's stdin and the runtime's state is process-global,
//! so the parent re-executes this test binary with a child-mode variable set,
//! running only `onnx_runtime_load_serve_child` with stdin closed. The stdio
//! loop sees end of input at once and `run` returns. The child asserts, then
//! prints `CHILD_PROVEN_MARKER`. The parent requires the child to exit with
//! success inside a hard timeout and its stdout to carry both the marker and
//! the harness's `1 passed; 0 failed`, so a child filter that names no test
//! fails the parent instead of passing it.

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

use aria_mcp::estate_posture::EstatePosture;
use aria_mcp::estate_registry::EstateOpening;
use aria_mcp::server::RuntimeEstate;
use genius_locus_kit::{EstateBackend, EstateRecord, EstateRecordKind};
use onnx_runtime_lib::{OnnxRuntimeError, LIBRARY_PATH_ENVIRONMENT_KEY};

use crate::scratch;
use scratch::ScratchDir;

/// Set in the child's environment; only then does the child test call `run`.
const CHILD_MODE_KEY: &str = "ARIA_MCP_ONNX_RUNTIME_LOAD_SERVE_CHILD";

/// Carries the estate directory from the parent to the child.
const CHILD_ESTATE_KEY: &str = "ARIA_MCP_ONNX_RUNTIME_LOAD_SERVE_ESTATE";

/// Carries the configured `ort_library` from the parent to the child.
const CHILD_LIBRARY_KEY: &str = "ARIA_MCP_ONNX_RUNTIME_LOAD_SERVE_LIBRARY";

/// The line the child prints once its assertion has passed. The harness never
/// prints it, so the parent sees it only when the child test ran to its end.
const CHILD_PROVEN_MARKER: &str = "serve child proven: ort_library is the configured ONNX Runtime path";

/// How long the parent waits for the child. The child opens a fresh transient
/// estate and serves until end of input, which comes at once.
const CHILD_TIMEOUT: Duration = Duration::from_secs(120);

/// Child half. Without the child-mode variable it does nothing, so a normal
/// test run passes it trivially. With it, it serves the parent's estate
/// through the real entry point, then asserts the configured runtime path.
#[test]
fn onnx_runtime_load_serve_child() {
    if std::env::var(CHILD_MODE_KEY).ok().as_deref() != Some("1") {
        return;
    }
    std::env::remove_var(LIBRARY_PATH_ENVIRONMENT_KEY);
    let directory = PathBuf::from(std::env::var_os(CHILD_ESTATE_KEY).expect("estate directory from the parent"));
    let ort_library = PathBuf::from(std::env::var_os(CHILD_LIBRARY_KEY).expect("ort_library from the parent"));
    let record = EstateRecord::with("onnx-load-serve", &directory, EstateRecordKind::Transient, EstateBackend::Sqlite);

    aria_mcp::runtime::run(
        "mootx01",
        "",
        None,
        RuntimeEstate::Sqlite {
            record,
            opening: EstateOpening::TRANSIENT,
            encryption_config: persistence_kit::EstateEncryptionConfig::plaintext(),
        },
        false,
        1_700_000_000_000,
    );

    assert_eq!(
        onnx_runtime_lib::initialize(None),
        Err(OnnxRuntimeError::LibraryNotFound(ort_library)),
        "the serve must configure ort_library as the process ONNX Runtime path"
    );
    println!("{CHILD_PROVEN_MARKER}");
}

#[test]
fn serve_configures_the_onnx_runtime_from_ort_library_with_recall_compression_disabled() {
    // The home and product base directories point here too, so the child never
    // reads or writes the operator's install: HOME and the XDG directories on
    // Unix, USERPROFILE, LOCALAPPDATA and APPDATA on Windows.
    let home = ScratchDir::new("onnx-load-serve");
    let estate_directory = home.join("estate");
    std::fs::create_dir_all(&estate_directory).expect("the estate directory must be creatable");
    // The library path sits inside the scratch directory and is never created.
    let ort_library = home.join("ort").join("libonnxruntime.dylib");
    let config_json = serde_json::json!({
        "recall_compression": {
            "enabled": false,
            "ort_library": ort_library.display().to_string(),
        }
    });
    std::fs::write(
        estate_directory.join("config.json"),
        serde_json::to_vec(&config_json).expect("config.json must serialize"),
    )
    .expect("config.json must be writable in the estate directory");

    let exe = std::env::current_exe().expect("current test binary");
    let child = Command::new(exe)
        .args(["--exact", "onnx_runtime_load_serve_tests::onnx_runtime_load_serve_child", "--nocapture", "--test-threads=1"])
        .env(CHILD_MODE_KEY, "1")
        .env(CHILD_ESTATE_KEY, &estate_directory)
        .env(CHILD_LIBRARY_KEY, &ort_library)
        .env_remove(LIBRARY_PATH_ENVIRONMENT_KEY)
        // Stdio and live: no HTTP transport, no frozen refusal.
        .env_remove("MOOTX01_HTTP_PORT")
        .env_remove(EstatePosture::ENVIRONMENT_KEY)
        .env("HOME", home.path())
        .env("TMPDIR", home.path())
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .env("USERPROFILE", home.path())
        .env("LOCALAPPDATA", home.join("AppData").join("Local"))
        .env("APPDATA", home.join("AppData").join("Roaming"))
        // Closed stdin: the stdio loop reads end of input and `run` returns.
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn child test binary");

    let (status, stdout_text, stderr_text) = crate::reexec::wait_for_output(child, CHILD_TIMEOUT);

    let status = status.unwrap_or_else(|| {
        panic!("the serve child did not exit within {CHILD_TIMEOUT:?}; stdout:\n{stdout_text}\nstderr:\n{stderr_text}")
    });
    assert!(
        status.success(),
        "the serve child must return and find ort_library configured; status {status}; stdout:\n{stdout_text}\nstderr:\n{stderr_text}"
    );
    assert!(
        stdout_text.lines().any(|line| line.starts_with("test result: ok. 1 passed; 0 failed;")),
        "the serve child must run exactly its one test; stdout:\n{stdout_text}\nstderr:\n{stderr_text}"
    );
    assert!(
        stdout_text.contains(CHILD_PROVEN_MARKER),
        "the serve child must reach the end of its assertion; stdout:\n{stdout_text}\nstderr:\n{stderr_text}"
    );
}
