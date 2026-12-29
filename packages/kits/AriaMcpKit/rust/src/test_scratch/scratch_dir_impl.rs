//! `ScratchDir`'s constructor and path accessors.

use std::path::{Path, PathBuf};

use super::ScratchDir;

impl ScratchDir {
    /// `<prefix>-<pid>-<uuid>` under the system temp directory. Nothing is
    /// created here. The process id keeps two test binaries from sharing a
    /// name; the UUID keeps two tests in one binary apart.
    pub fn new(prefix: &str) -> Self {
        let name = format!("{prefix}-{}-{}", std::process::id(), uuid::Uuid::new_v4());
        Self { path: std::env::temp_dir().join(name) }
    }

    /// The root path. Nothing is created.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// `name` under the root. Nothing is created.
    // Only the in-module tests join; the test-seams build compiles it unused.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn join(&self, name: impl AsRef<Path>) -> PathBuf {
        self.path.join(name)
    }

    /// The root with symlinks resolved; the root must exist. The installed-package
    /// reads report the paths they are given, and on macOS the temp directory sits
    /// behind the `/var` to `/private/var` symlink, so those tests compare this form.
    pub fn canonical(&self) -> PathBuf {
        std::fs::canonicalize(&self.path).expect("scratch root exists")
    }
}
