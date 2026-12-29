// codechi:test rit
//! The dream open configures the process ONNX Runtime from `ort_library`, with
//! recall compression disabled and `ORT_DYLIB_PATH` unset.
//!
//! Gates R-140 G-1 (a) at the dream entry: `run_one_dreaming_cycle_with_after_open` opens a
//! non-federated SQLite estate whose settings directory is the estate file's
//! parent. Its `config.json` disables recall compression and names an
//! `ort_library` that is not on disk. The dream path must hand that
//! `recall_compression.ort_library` to `onnx_runtime_lib::configure_library_path`,
//! so the process's `onnx_runtime_lib::initialize(None)`, called after the cycle
//! returns, refuses exactly that path as `LibraryNotFound`. Without the configure
//! step nothing names the path, and with `ORT_DYLIB_PATH` unset the request
//! reports `NoLibraryPath`, which is the failure this test exists to show. The
//! test asserts the configured path after the cycle; it does not observe whether
//! the step ran before or after the estate opened. The unit test
//! `dream_records_the_onnx_runtime_path_from_the_estate_directory_before_it_opens`
//! in `src/dream_runner.rs` checks that order in the helper using injected
//! callbacks.
//!
//! The cycle's own result is not asserted: it may be `Ok` or `Err`. The test
//! checks only that the cycle returns instead of panicking, and that the runtime
//! path it configured is the one named in the settings.
//!
//! The runtime's state is process-global and cannot be reset, so the test runs
//! its body in a fresh exact-test child. The library path is missing on purpose:
//! a refusal of a real file is remembered for the whole process.

use aria_mcp::dream_runner::run_one_dreaming_cycle_with_after_open;
use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use onnx_runtime_lib::{OnnxRuntimeError, LIBRARY_PATH_ENVIRONMENT_KEY};

use crate::scratch;
use scratch::ScratchDir;

/// Deterministic epoch-seconds instant for the cycle. The cycle's outcome is
/// not asserted, so any value works.
const NOW: f64 = 1_700_000_000.0;

/// Fixed dream session id, minted by the caller in production. Any value works
/// here because the cycle's markers are not asserted.
const SESSION_ID: &str = "0f1e2d3c-4b5a-4697-8877-665544332211";

/// A dream run over a non-federated estate whose directory's `config.json`
/// names `recall_compression.ort_library` (recall compression disabled,
/// `ORT_DYLIB_PATH` unset) configures the process ONNX Runtime path to that
/// library: after the cycle returns, the process refuses it as `LibraryNotFound`
/// with the same path.
#[test]
fn dream_open_configures_the_onnx_runtime_from_ort_library_with_recall_compression_disabled() {
    // onnx_runtime_lib::initialize, including ONNX model builders, reads the process library path.
    if crate::reexec::run_in_child() {
        return;
    }

    std::env::remove_var(LIBRARY_PATH_ENVIRONMENT_KEY);

    // The estate file and its config.json share one scratch directory, which
    // is the settings directory the non-federated dream open reads. The library
    // path sits inside it and is never created.
    let scratch = ScratchDir::new("onnx-load-dream");
    let estate_path = scratch.join("estate.sqlite").to_string_lossy().into_owned();
    let ort_library = scratch.join("ort").join("libonnxruntime.dylib");
    let config_json = serde_json::json!({
        "recall_compression": {
            "enabled": false,
            "ort_library": ort_library.display().to_string(),
        }
    });
    std::fs::write(
        scratch.join("config.json"),
        serde_json::to_vec(&config_json).expect("config.json must serialize"),
    )
    .expect("config.json must be writable in the scratch directory");

    // The cycle returns early when the estate file is absent, before any open.
    // Create the estate first so the run reaches the open.
    let registry = EstateRegistry::new_sqlite_with(&estate_path, "onnx-load-dream-owner", EstateOpening::TRANSIENT, persistence_kit::EstateEncryptionConfig::plaintext())
        .expect("a fresh SQLite estate must open for the dream run");
    drop(registry);

    // The outcome is not asserted: the test needs the call to return, not to succeed.
    let _outcome = run_one_dreaming_cycle_with_after_open(
        &estate_path,
        "onnx-load-dream-owner",
        EstateOpening::TRANSIENT,
        persistence_kit::EstateEncryptionConfig::plaintext(),
        NOW,
        SESSION_ID,
        || Ok(()),
    );

    assert_eq!(
        onnx_runtime_lib::initialize(None),
        Err(OnnxRuntimeError::LibraryNotFound(ort_library)),
        "the dream open must configure ort_library as the process ONNX Runtime path"
    );
}
