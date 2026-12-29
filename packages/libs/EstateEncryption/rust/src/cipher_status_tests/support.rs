//! Helpers the `cipher_status_tests` pieces share: the key, the expected refusal, and
//! the check that a refused open wrote nothing.

use crate::*;
use std::path::{Path, PathBuf};

/// The key V4 to V8 use: 32 bytes, the same vector the other modules use.
pub(super) const KEY: [u8; 32] = [7u8; 32];

/// `path` with `suffix` appended to its file name, as SQLite names a sibling
/// (`estate.sqlite-wal`).
pub(super) fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

/// The refusal for the schema `schema`, built directly so the expected value does not
/// depend on any helper the implementation adds.
pub(super) fn inactive(schema: &str) -> MigrationError {
    MigrationError::CipherInactive { schema: schema.to_string() }
}

/// The failures, if any, for a path that must hold no page and have no SQLite sibling:
/// the main file is absent or zero bytes, and `-wal`, `-shm` and `-journal` are absent.
pub(super) fn nothing_written(path: &Path) -> Vec<String> {
    let mut failures = Vec::new();
    match std::fs::metadata(path) {
        Ok(meta) if meta.len() != 0 => {
            failures.push(format!("{} holds {} bytes, a page was written", path.display(), meta.len()))
        }
        _ => {}
    }
    for suffix in ["-wal", "-shm", "-journal"] {
        let sibling = with_suffix(path, suffix);
        if sibling.exists() {
            failures.push(format!("{} exists", sibling.display()));
        }
    }
    failures
}
