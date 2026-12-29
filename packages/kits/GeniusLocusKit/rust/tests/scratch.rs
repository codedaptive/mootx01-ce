//! Per-test scratch directories under the system temp directory.
//!
//! `ScratchDir::new` creates a uniquely named directory; dropping the value
//! removes it with everything inside. Test binaries build with
//! `panic = "unwind"`, so a failing assertion unwinds through the test's
//! frame and drops the guard: the directory goes on pass and on fail.
//! SQLite files placed inside take their `-wal` / `-shm` siblings with them,
//! and an estate's `encode.drain.lease` beside its database is the test's
//! own, never one shared through the temp root with every other process.
//! A test that closes and reopens a path keeps the guard bound for the whole
//! test (`let scratch = ...`; a bare `_` would drop it at once).
//!
//! Each test binary that needs it declares it as a module (in `main.rs`, or
//! `mod scratch;` in a standalone test file), and `src/lib.rs` includes this
//! file as `test_scratch` for the unit tests. A binary that uses only part of
//! the surface would warn on the rest.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

/// A temp directory removed when the value drops.
pub struct ScratchDir {
    path: PathBuf,
}

impl ScratchDir {
    /// Creates `<temp>/glk-<tag>-<uuid>`.
    pub fn new(tag: &str) -> Self {
        let path = std::env::temp_dir().join(format!("glk-{tag}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&path).expect("create scratch directory");
        ScratchDir { path }
    }

    /// The directory this guard owns; removed on drop.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// `name` inside the directory, as the `String` a SQLite backend takes.
    pub fn file(&self, name: &str) -> String {
        self.path.join(name).to_string_lossy().into_owned()
    }
}

/// Reads as the directory path, so `dir.join(..)` and `&dir` work where a
/// `&Path` is expected.
impl std::ops::Deref for ScratchDir {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.path
    }
}

impl AsRef<Path> for ScratchDir {
    fn as_ref(&self) -> &Path {
        &self.path
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}
