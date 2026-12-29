// codechi:test zit
use std::path::{Path, PathBuf};

use crate::runtime_state::STATE;
use crate::{configure_library_path, initialize, OnnxRuntimeError};

#[test]
fn relative_and_missing_paths_are_refused_before_any_load() {
    assert_eq!(
        initialize(Some(Path::new("relative/libonnxruntime.dylib"))),
        Err(OnnxRuntimeError::LibraryNotFound(PathBuf::from("relative/libonnxruntime.dylib")))
    );
    assert_eq!(initialize(Some(Path::new(""))), Err(OnnxRuntimeError::LibraryNotFound(PathBuf::new())));
    let missing = std::env::temp_dir().join("onnx-runtime-lib-missing-library.dylib");
    assert_eq!(initialize(Some(&missing)), Err(OnnxRuntimeError::LibraryNotFound(missing)));
}

#[test]
fn none_follows_the_loaded_runtime() {
    // Once a runtime is loaded, `initialize(None)` reports that runtime and
    // ignores the configured path. A real load needs an installed library,
    // which unit tests do not have, so the loaded state is set directly.
    let pid = std::process::id();
    let loaded_file = std::env::temp_dir().join(format!("onnx-runtime-lib-loaded-{pid}.dylib"));
    let other_file = std::env::temp_dir().join(format!("onnx-runtime-lib-other-{pid}.dylib"));
    std::fs::write(&loaded_file, "not a library").unwrap();
    std::fs::write(&other_file, "not a library").unwrap();
    let loaded = loaded_file.canonicalize().unwrap();
    STATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).loaded = Some(loaded.clone());
    configure_library_path(&other_file);
    let result = initialize(None);
    // The shared state is restored before asserting, so a failed assertion
    // does not leave the unit-test binary's state changed for the other tests.
    {
        let mut state = STATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        state.loaded = None;
        state.configured = None;
    }
    let _ = std::fs::remove_file(&loaded_file);
    let _ = std::fs::remove_file(&other_file);
    assert_eq!(result, Ok(loaded));
}
