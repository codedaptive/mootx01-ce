use std::path::{Path, PathBuf};

pub(crate) struct TempDir(PathBuf);

impl std::ops::Deref for TempDir {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for TempDir {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        make_removable(&self.0);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(crate) fn tmp_dir(label: &str) -> TempDir {
    tmp_dir_in(&std::env::temp_dir(), label)
}

pub(crate) fn tmp_dir_in(base: &Path, label: &str) -> TempDir {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT_NAME: AtomicU64 = AtomicU64::new(0);
    loop {
        let n = NEXT_NAME.fetch_add(1, Ordering::Relaxed);
        let dir = base.join(format!(
            "com.mootx01.mpi-tests-{label}-{}-{n}",
            std::process::id()
        ));
        match std::fs::create_dir(&dir) {
            Ok(()) => return TempDir(dir),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => panic!("create scratch directory {}: {error}", dir.display()),
        }
    }
}

#[cfg(unix)]
fn make_removable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let Ok(metadata) = std::fs::symlink_metadata(path) else {
        return;
    };
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return;
    }
    let mode = metadata.permissions().mode() | 0o700;
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode));
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            make_removable(&entry.path());
        }
    }
}

#[cfg(not(unix))]
fn make_removable(_path: &Path) {}

pub(crate) fn read_config(dir: &Path) -> serde_json::Value {
    let bytes = std::fs::read(dir.join("config.json")).expect("read config.json");
    serde_json::from_slice(&bytes).expect("config.json must parse after the write")
}
