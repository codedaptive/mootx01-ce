use std::path::PathBuf;

pub(crate) struct RelativeEstates(pub(crate) PathBuf);

impl Drop for RelativeEstates {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
        let _ = std::fs::remove_dir_all(format!("{}.key-backup", self.0.display()));
    }
}
