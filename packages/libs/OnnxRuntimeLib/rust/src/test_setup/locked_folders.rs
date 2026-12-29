use std::fs::{set_permissions, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

pub(crate) struct LockedFolders<'a>(pub(crate) Vec<&'a Path>);

impl<'a> LockedFolders<'a> {
    pub(crate) fn lock(&mut self, folder: &'a Path, mode: u32) {
        self.0.push(folder);
        set_permissions(folder, Permissions::from_mode(mode)).unwrap();
    }
}

impl Drop for LockedFolders<'_> {
    fn drop(&mut self) {
        for folder in &self.0 {
            let _ = set_permissions(folder, Permissions::from_mode(0o700));
        }
    }
}
