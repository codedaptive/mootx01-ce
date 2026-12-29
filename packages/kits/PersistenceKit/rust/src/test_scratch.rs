//! Scratch directories for this crate's unit tests (`cfg(test)` only).
//!
//! A test that writes files makes a `ScratchDir`; dropping it removes the
//! directory and everything in it (the database and its `-wal`/`-shm`
//! sidecars, key files, shards). `Drop` runs when the test passes and when it
//! panics, so a failing test leaves nothing behind. The integration tests in
//! `rust/tests/` carry the same two types in `tests/common`, where `Scratched`
//! also implements `DerefMut` and `AsRef<Path>`; the unit tests need neither.

/// A uniquely named directory under the system temp directory, removed when
/// dropped.
pub(crate) struct ScratchDir(std::path::PathBuf);

impl ScratchDir {
    /// Create `<temp>/<tag>-<32 hex>`.
    pub(crate) fn new(tag: &str) -> ScratchDir {
        let dir = std::env::temp_dir().join(format!("{tag}-{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("create scratch dir {dir:?}: {e}"));
        ScratchDir(dir)
    }

    /// The directory.
    pub(crate) fn path(&self) -> &std::path::Path {
        &self.0
    }

    /// The path of `name` inside the directory, as a string.
    pub(crate) fn file(&self, name: &str) -> String {
        self.0.join(name).to_string_lossy().into_owned()
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A value that owns the scratch directory its files live in. It derefs to
/// the value, and drops the value (closing its connections) before removing
/// the directory.
pub(crate) struct Scratched<T> {
    value: T,
    _dir: ScratchDir,
}

impl<T> Scratched<T> {
    /// Tie `value` to `dir`.
    pub(crate) fn new(value: T, dir: ScratchDir) -> Scratched<T> {
        Scratched { value, _dir: dir }
    }
}

impl<T> std::ops::Deref for Scratched<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}
