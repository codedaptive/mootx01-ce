// codechi:test rit
//! EstateHost launch configures the process ONNX Runtime from `ort_library`, with
//! recall compression disabled and `ORT_DYLIB_PATH` unset.
//!
//! Gates R-140 G-1 (a) at the estate-open entry: when a host starts, the
//! `recall_compression.ort_library` named in the settings directory's
//! `config.json` must become the process's ONNX Runtime path through
//! `onnx_runtime_lib::configure_library_path`, whether or not
//! `recall_compression.enabled` is true. The settings file here disables recall
//! compression and names a library that is not on disk. After `start`, the
//! process's `onnx_runtime_lib::initialize(None)` must refuse exactly that path
//! as `LibraryNotFound`. Without the host's configure step and with
//! `ORT_DYLIB_PATH` unset, the request reports `NoLibraryPath`, which is the
//! failure this test exists to show.
//!
//! The runtime's state is process-global and cannot be reset, so the test runs
//! its body in a fresh exact-test child. The library path is missing on purpose:
//! a refusal of a real file is remembered for the whole process.

use aria_mcp::estate_host::{EstateHost, EstateHostOwnership};
use aria_mcp::estate_registry::EstateRegistry;
use onnx_runtime_lib::{OnnxRuntimeError, LIBRARY_PATH_ENVIRONMENT_KEY};

use crate::hermetic_config::hermetic_config;
use crate::open_transient_mount::open_transient_mount;
use crate::scratch;
use scratch::ScratchDir;

/// Starting a host whose settings directory names `recall_compression.ort_library`
/// (recall compression disabled, `ORT_DYLIB_PATH` unset) configures the process
/// ONNX Runtime path to that library, so the process refuses it as
/// `LibraryNotFound` with the same path.
#[test]
fn host_launch_configures_the_onnx_runtime_from_ort_library_with_recall_compression_disabled() {
    // onnx_runtime_lib::initialize, including ONNX model builders, reads the process library path.
    if crate::reexec::run_in_child() {
        return;
    }

    std::env::remove_var(LIBRARY_PATH_ENVIRONMENT_KEY);

    // The library path sits inside the settings scratch directory and is never
    // created, so the refusal is the missing-file one.
    let settings = ScratchDir::new("onnx-load-host-settings");
    let ort_library = settings.join("ort").join("libonnxruntime.dylib");
    let config_json = serde_json::json!({
        "recall_compression": {
            "enabled": false,
            "ort_library": ort_library.display().to_string(),
        }
    });
    std::fs::write(
        settings.join("config.json"),
        serde_json::to_vec(&config_json).expect("config.json must serialize"),
    )
    .expect("config.json must be writable in the scratch directory");

    let registry = EstateRegistry::new_inmemory();
    let (_pool, mut config) = hermetic_config(EstateHostOwnership::Host);
    config.settings_directory = Some(settings.path().to_path_buf());
    let mut host = EstateHost::new(open_transient_mount(&registry), config);
    host.start().expect("the host must start with recall compression disabled");

    assert_eq!(
        onnx_runtime_lib::initialize(None),
        Err(OnnxRuntimeError::LibraryNotFound(ort_library)),
        "estate host launch must configure ort_library as the process ONNX Runtime path"
    );

    host.stop();
}
