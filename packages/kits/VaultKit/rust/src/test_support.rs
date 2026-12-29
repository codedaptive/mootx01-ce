//! Test-only support: the temporary path guard.
//!
//! Tests can hold a [`TempPath`] and let it drop at the end of the test.
//! Removal is attempted in `Drop`, including when an assertion panics. A
//! `remove_dir_all` call at the foot of a test body never runs on a panic,
//! and leaves the directory behind.
//!
//! This file is not public API. It is compiled in:
//!
//! * the library's unit tests, as `crate::test_support` (`#[cfg(test)]` in
//!   `lib.rs`);
//! * the unit-group and integration-group programs, through `tests/common/mod.rs`,
//!   which includes this file with `#[path]`. Each program's test files share a
//!   copy and use a subset of the items, so `tests/common/mod.rs` allows dead code.

use std::path::{Path, PathBuf};

use uuid::Uuid;

/// A uniquely named path under the OS temp directory, removed on drop.
///
/// The guard does not write anything itself. [`TempPath::dir`] creates its
/// directory. [`TempPath::file`] only reserves the name, and the test writes
/// the file.
pub(crate) struct TempPath {
    path: PathBuf,
}

impl TempPath {
    /// Create an empty directory `<temp>/<prefix>-<uuid>` and return its guard.
    ///
    /// The uuid suffix keeps concurrent test runs from sharing a path.
    pub(crate) fn dir(prefix: &str) -> Self {
        let path = std::env::temp_dir().join(format!("{prefix}-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&path).expect("temp dir must be creatable");
        Self { path }
    }

    /// Reserve the name `<temp>/<prefix>-<uuid>.<ext>` without creating it.
    pub(crate) fn file(prefix: &str, ext: &str) -> Self {
        let path = std::env::temp_dir().join(format!("{prefix}-{}.{ext}", Uuid::new_v4()));
        Self { path }
    }

    /// The reserved path.
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempPath {
    /// Remove the path and any SQLite sidecars. Errors are ignored: a cleanup
    /// failure must not turn a passing test red, and must not replace the
    /// panic that is already unwinding through this drop (a second panic
    /// during unwinding aborts the test binary).
    fn drop(&mut self) {
        // symlink_metadata does not follow links. A symlink planted at the path
        // is removed as a link, and its target is left alone. The directory
        // branch is taken only for a real directory.
        match std::fs::symlink_metadata(&self.path) {
            Ok(meta) if meta.is_dir() => {
                let _ = std::fs::remove_dir_all(&self.path);
            }
            Ok(_) => {
                let _ = std::fs::remove_file(&self.path);
            }
            Err(_) => {}
        }
        // A SQLite database opened in WAL or rollback-journal mode leaves these
        // next to the main file. They are removed with it.
        for suffix in ["-wal", "-shm", "-journal"] {
            let mut sidecar = self.path.clone().into_os_string();
            sidecar.push(suffix);
            let _ = std::fs::remove_file(PathBuf::from(sidecar));
        }
    }
}
