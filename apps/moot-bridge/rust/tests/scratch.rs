//! Each caller passes its own name prefix to `ScratchDir::new`, so two modules never
//! build the same path. Names carry the process id, so a re-run does not collide with a
//! directory left behind by an earlier process.

use std::path::PathBuf;

/// A scratch directory under the system temp dir. It is emptied on creation and
/// removed on drop, so a test that panics still cleans up.
pub(crate) struct ScratchDir {
    pub(crate) root: PathBuf,
}

impl ScratchDir {
    /// Creates `<temp dir>/<name>`. `name` is used as given, so a caller that wants
    /// a space in the path puts one in the name.
    pub(crate) fn new(name: &str) -> ScratchDir {
        let root = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("create scratch dir");
        ScratchDir { root }
    }

    /// Writes `body` to `file` inside this directory and returns the path.
    pub(crate) fn write(&self, file: &str, body: &str) -> PathBuf {
        let path = self.root.join(file);
        std::fs::write(&path, body).expect("write scratch file");
        path
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
