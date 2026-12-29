//! Scratch roots for the integration tests, removed when their guard drops.
//!
//! The shared program declares this helper once in `tests/main.rs`; its test
//! modules import `crate::scratch` because integration tests cannot see the
//! library's `cfg(test)` items. The content mirrors
//! `src/test_support/scratch_dir.rs`.
//!
//! Dead-code lints are allowed here because platform-specific tests use only
//! the methods they need.
//!
//! It also holds `resident_start`, the lock that keeps the program's tests from
//! starting more than one resident `serve` at a time.

use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

/// Held by a test while a resident `serve` it started is running. A resident's
/// start (the default estate's open, then each mount's, the listener bind, then
/// each estate's host) took about 23 s per test on a loaded machine, measured
/// with the tests run one at a time. Five such starts at once each overran the
/// 60 s limit their tests allow, so the tests that start a resident take turns.
/// A test that panicked while holding the lock leaves nothing behind that the
/// next one depends on, so a poisoned lock is taken as is.
#[allow(dead_code)]
pub fn resident_start() -> MutexGuard<'static, ()> {
    static RESIDENT_START: Mutex<()> = Mutex::new(());
    RESIDENT_START.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// A unique path under `std::env::temp_dir()`, removed recursively on drop.
#[allow(dead_code)]
pub struct ScratchDir {
    path: PathBuf,
}

#[allow(dead_code)]
impl ScratchDir {
    /// `<prefix>-<pid>-<uuid>` under the system temp directory. Nothing is
    /// created here.
    pub fn new(prefix: &str) -> Self {
        let name = format!("{prefix}-{}-{}", std::process::id(), uuid::Uuid::new_v4());
        Self { path: std::env::temp_dir().join(name) }
    }

    /// The root path. Nothing is created.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// `name` under the root. Nothing is created.
    pub fn join(&self, name: impl AsRef<Path>) -> PathBuf {
        self.path.join(name)
    }
}

impl Deref for ScratchDir {
    type Target = Path;

    /// The root path, so a guard passes wherever a `&Path` is expected.
    fn deref(&self) -> &Path {
        &self.path
    }
}

impl AsRef<Path> for ScratchDir {
    /// The root path, so a guard is accepted wherever `impl AsRef<Path>` is.
    fn as_ref(&self) -> &Path {
        &self.path
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        // Runs on a pass, and during unwinding after a panic. A root that was
        // never created, or was already removed, is not an error.
        let _ = std::fs::remove_dir_all(&self.path);
    }
}
