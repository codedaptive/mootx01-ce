// codechi:test rit
use std::path::Path;

use super::format_reuse_open_error;

#[test]
fn reuse_open_initialization_refusal_preserves_display_text() {
    let error = persistence_kit::StorageError::SqliteInitializeFailed { rc: 21 };
    let expected = error.to_string();
    assert_eq!(
        format_reuse_open_error(error, Path::new("reused-estate.sqlite")),
        expected
    );
}

#[test]
fn reuse_open_backend_error_includes_estate_path() {
    let error = persistence_kit::StorageError::BackendError {
        underlying: "backend refused".to_string(),
    };
    assert_eq!(
        format_reuse_open_error(error, Path::new("reused-estate.sqlite")),
        "cannot inspect reused estate reused-estate.sqlite: backend error: backend refused"
    );
}
