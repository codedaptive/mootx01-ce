use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq)]
pub enum BackupBesideSetup {
    Absent,
    File,
    ExistingCopy,
    ExistingDirectoryCopy,
    Directory,
    ReadOnlyParent,
}

impl BackupBesideSetup {
    pub fn prepare(&self, dir: &Path) -> PathBuf {
        let file = dir.join("config.toml");
        let existing = dir.join("config.toml.bak-20231114-221320");
        match self {
            Self::Absent => {}
            Self::File | Self::ReadOnlyParent => std::fs::write(&file, b"new").unwrap(),
            Self::ExistingCopy => {
                std::fs::write(&file, b"new").unwrap();
                std::fs::write(&existing, b"old").unwrap();
            }
            Self::ExistingDirectoryCopy => {
                std::fs::write(&file, b"new").unwrap();
                std::fs::create_dir_all(&existing).unwrap();
                std::fs::write(existing.join("inside.txt"), b"old").unwrap();
            }
            Self::Directory => {
                std::fs::create_dir_all(file.join("nested")).unwrap();
                std::fs::write(file.join("nested").join("leaf.txt"), b"leaf").unwrap();
            }
        }
        if *self == Self::ReadOnlyParent {
            let mut permissions = std::fs::metadata(dir).unwrap().permissions();
            permissions.set_readonly(true);
            std::fs::set_permissions(dir, permissions).unwrap();
        }
        file
    }
}
