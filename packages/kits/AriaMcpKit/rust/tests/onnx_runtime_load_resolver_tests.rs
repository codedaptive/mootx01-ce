// codechi:test rit
//! The process runtime follows profile selection even when compression is disabled.

use aria_mcp::runtime::configure_onnx_runtime_from_settings;
use onnx_runtime_lib::{OnnxRuntimeError, LIBRARY_PATH_ENVIRONMENT_KEY};
use serde_json::json;

use crate::scratch;
use scratch::ScratchDir;

#[test]
fn runtime_library_uses_the_selected_profile_then_the_block_and_ignores_unusable_settings() {
    // onnx_runtime_lib::initialize, including ONNX model builders, reads the process library path.
    if crate::reexec::run_in_child() {
        return;
    }

    // Runtime configuration is process-wide; unrelated host/dream readers stay outside this child.
    std::env::remove_var(LIBRARY_PATH_ENVIRONMENT_KEY);
    let paths = ScratchDir::new("onnx-load-resolver-paths");
    let profile_library = paths.join("profile-library");
    let block_library = paths.join("block-library");
    let mootdd_library = paths.join("mootdd-library");
    let auto_library = paths.join("auto-library");

    // Missing absolute paths never load a runtime or latch a loader refusal,
    // so each case can replace the process configuration in this one test.
    for (name, block, expected) in [
        (
            "selected-profile",
            json!({
                "enabled": false,
                "model": "mbert",
                "ort_library": block_library,
                "profiles": {
                    "mbert": {
                        "onnx_model": paths.join("model.onnx"),
                        "tokenizer_json": paths.join("tokenizer.json"),
                        "ort_library": profile_library,
                    }
                },
            }),
            &profile_library,
        ),
        (
            "no-selected-profile",
            json!({"model": "mootdd", "ort_library": mootdd_library}),
            &mootdd_library,
        ),
        (
            "uninstalled-auto-profile",
            json!({"model": "auto", "ort_library": auto_library}),
            &auto_library,
        ),
        ("no-library", json!({"model": "mootdd"}), &auto_library),
        (
            "non-string-library",
            json!({"model": "mootdd", "ort_library": 42}),
            &auto_library,
        ),
    ] {
        let settings = ScratchDir::new(&format!("onnx-load-resolver-{name}"));
        std::fs::write(
            settings.join("config.json"),
            serde_json::to_vec(&json!({"recall_compression": block})).unwrap(),
        )
        .unwrap();
        configure_onnx_runtime_from_settings(Some(settings.path()));
        assert_eq!(
            onnx_runtime_lib::initialize(None),
            Err(OnnxRuntimeError::LibraryNotFound(expected.clone())),
            "{name}",
        );
    }

    for (name, contents) in [
        ("absent-config", None),
        ("malformed-config", Some("not JSON")),
        ("absent-section", Some("{}")),
    ] {
        let settings = ScratchDir::new(&format!("onnx-load-resolver-{name}"));
        if let Some(contents) = contents {
            std::fs::write(settings.join("config.json"), contents).unwrap();
        }
        configure_onnx_runtime_from_settings(Some(settings.path()));
        assert_eq!(
            onnx_runtime_lib::initialize(None),
            Err(OnnxRuntimeError::LibraryNotFound(auto_library.clone())),
            "{name} must preserve the last configured library",
        );
    }
}
