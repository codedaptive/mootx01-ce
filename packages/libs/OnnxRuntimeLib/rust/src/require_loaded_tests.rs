// codechi:test zit
use std::path::PathBuf;

use super::require_loaded;
use crate::runtime_state::RuntimeState;
use crate::OnnxRuntimeError;

#[test]
fn require_loaded_refuses_until_a_runtime_is_loaded() {
    let rows = [
        ("never loaded", None, Err(OnnxRuntimeError::RuntimeNotLoaded)),
        ("loaded", Some(PathBuf::from("/a/libonnxruntime.so")), Ok(())),
    ];
    for (label, loaded, expected) in rows {
        let state = RuntimeState { configured: Some(PathBuf::from("/a/libonnxruntime.so")), loaded, refused: None };
        assert_eq!(require_loaded(&state), expected, "{label}");
    }
}
