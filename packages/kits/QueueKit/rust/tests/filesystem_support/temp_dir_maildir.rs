use std::path::PathBuf;

use super::TempDir;

impl TempDir {
    pub fn cur(&self) -> PathBuf {
        self.path.join("cur")
    }

    pub fn done(&self) -> PathBuf {
        self.path.join("done")
    }

    pub fn new_dir(&self) -> PathBuf {
        self.path.join("new")
    }

    pub fn claim(&self) -> PathBuf {
        self.path.join("claim")
    }

    pub fn tmp(&self) -> PathBuf {
        self.path.join("tmp")
    }
}
