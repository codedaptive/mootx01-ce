use queuekit::FilesystemBackend;

use super::make_dir;

pub fn dir_backend() -> (FilesystemBackend, std::path::PathBuf) {
    let dir = make_dir("awaitdrain");
    let backend = FilesystemBackend::new(&dir, 1).unwrap();
    (backend, dir)
}
