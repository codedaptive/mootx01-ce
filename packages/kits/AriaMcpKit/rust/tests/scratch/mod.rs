//! Scratch directories for integration tests.
//!
//! A test that writes to disk takes a `ScratchDir` and keeps it bound to a
//! named variable for the whole test body. Every file the test writes goes
//! inside that directory, including SQLite `-wal` and `-shm` siblings. When
//! the guard drops, the directory and everything under it is removed, whether
//! the test returned normally or unwound from a failed assertion.
//!
//! The guard is written in-repo on purpose: `tempfile` is not a dev-dependency
//! of this crate, and adding one needs a separate approval.
//!
//! Each test program that uses this helper declares it once: `tests/main.rs`,
//! `tests/integration/main.rs` and `tests/validation/main.rs`; the `stdio`,
//! `contradictions` and `estate_map_cluster_a` programs do not use it.
//! Test modules import it through `crate::scratch`; dead-code lints are allowed
//! module-wide because a filtered run may use only part of the helper.

#![allow(dead_code)]

use std::path::{Path, PathBuf};

/// A uniquely named directory, under the system temp directory unless it was made
/// with `new_in`. The directory is removed when the guard is dropped.
pub struct ScratchDir {
    path: PathBuf,
}

impl ScratchDir {
    /// Creates a fresh directory named `<prefix>-<pid>-<uuid v4>` under the
    /// system temp directory. The UUID keeps parallel tests from sharing a
    /// directory, including tests re-executed in fresh child processes.
    pub fn new(prefix: &str) -> Self {
        Self::new_in(&std::env::temp_dir(), prefix)
    }

    /// Creates the same kind of directory directly under `root`. Use this only
    /// when the path must sit under a specific directory, such as an import root
    /// that the code under test accepts. Otherwise use `new`.
    pub fn new_in(root: &Path, prefix: &str) -> Self {
        let path = root.join(format!(
            "{prefix}-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4()
        ));
        let mut builder = std::fs::DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            // Owner-only. The temp directory is shared on unix, and a scratch
            // estate must not be readable by other local users.
            builder.mode(0o700);
        }
        builder
            .create(&path)
            .expect("scratch directory must be creatable");
        Self { path }
    }

    /// The directory this guard owns.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// A path inside the directory. The path is not created.
    pub fn join(&self, relative: impl AsRef<Path>) -> PathBuf {
        self.path.join(relative)
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        // Errors are ignored on purpose. A failed removal must not turn a
        // passing test into a panic, and must not mask the panic that is
        // already unwinding through this drop.
        let _ = std::fs::remove_dir_all(&self.path);
    }
}
