use queuekit::FilesystemBackend;

use super::TempDir;

pub fn make_backend(dir: &TempDir) -> FilesystemBackend {
    FilesystemBackend::new(&dir.path, 1).expect("make FilesystemBackend")
}
