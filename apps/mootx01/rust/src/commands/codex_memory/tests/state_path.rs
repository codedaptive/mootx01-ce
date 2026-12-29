// codechi:test rit
use super::super::*;

// Hook tests.
#[test]
fn state_path_sanitizes_session_id() {
    let path = state_path("thread/../../secret");
    assert!(!path.file_name().unwrap().to_string_lossy().contains('/'));
    assert!(path.to_string_lossy().contains("codex-memory"));
}
