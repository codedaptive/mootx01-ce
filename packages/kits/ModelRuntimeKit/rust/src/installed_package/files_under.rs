use super::{InstalledModelPackage, PinnedFile};

impl InstalledModelPackage {
    pub fn files_under(&self, asset: &str) -> Vec<PinnedFile> {
        self.files.iter().filter(|file| {
            file.path == asset || file.path.strip_prefix(asset).is_some_and(|rest| rest.starts_with('/'))
        }).cloned().collect()
    }
}
