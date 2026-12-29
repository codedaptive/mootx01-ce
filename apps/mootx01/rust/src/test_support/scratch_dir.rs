//! `ScratchDir`: scratch paths for the unit tests and the integration group,
//! removed when their guard drops.
//!
//! A test that removes its fixture after its asserts leaks the fixture the
//! moment an assert panics, because the removal line never runs. A `ScratchDir`
//! owns the path instead: `Drop` runs during unwinding too, so the tree goes on
//! a pass and on a panic alike.
//!
//! Construction touches no disk. Each test creates the directories and files it
//! needs; the guard only owns their removal. A path that a test expects to be
//! absent is still joined under the guard, so a code path that creates it
//! cannot leak it.
//!
//! This is not `tempfile::TempDir`: that creates its directory up front and
//! names it with a leading dot, and these tests point product paths at a root
//! that may not exist yet. The name is unique by process id and UUID, so two
//! test binaries, and two tests in one binary, never share a root.
//!
//! Its tests are in tests/integration/test_support_scratch_dir/scratch_dir.rs.

use std::ops::Deref;
use std::path::{Path, PathBuf};

/// A unique path under `std::env::temp_dir()`, removed recursively on drop.
pub struct ScratchDir {
    path: PathBuf,
}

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
