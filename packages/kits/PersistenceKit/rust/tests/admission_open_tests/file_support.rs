//! Setup for the admission tests: file bytes, sidecars and directory snapshots, and the checks on what `admit` returned.

use super::*;

/// Header bytes 18-19 of the file at `path`.
pub(super) fn header_18_19(path: &Path) -> [u8; 2] {
    let bytes = std::fs::read(path).expect("read estate file");
    assert!(bytes.len() >= 20, "the estate file holds a header: {} bytes", bytes.len());
    [bytes[18], bytes[19]]
}

/// The bytes of `path`; panics when it does not read, so a failed read never
/// compares equal to another failed read.
pub(super) fn bytes(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("read {path:?}: {e}"))
}

/// `path` with `suffix` appended to its final component.
pub(super) fn sidecar(path: &Path, suffix: &str) -> PathBuf {
    PathBuf::from(format!("{}{suffix}", path.to_string_lossy()))
}

/// Whether anything (a link included) is at `path`.
pub(super) fn exists(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

/// No `-wal`, `-shm` or `-journal` beside `path`.
pub(super) fn assert_no_sidecars(path: &Path) {
    for suffix in ["-wal", "-shm", "-journal"] {
        let p = sidecar(path, suffix);
        assert!(!exists(&p), "no {suffix} sidecar may exist beside the estate: {p:?}");
    }
}

/// One entry of a directory snapshot: kind, length, modification time, and the
/// bytes of a regular file.
pub(super) type Entry = (bool, u64, SystemTime, Vec<u8>);

/// Every entry under `root`, recursively, keyed by its path relative to
/// `root`: a listing plus mtimes and contents, so an added, removed, rewritten
/// or touched entry shows as a difference. An absent root is empty.
pub(super) fn snapshot(root: &Path) -> BTreeMap<PathBuf, Entry> {
    let mut out = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => panic!("list {dir:?}: {e}"),
        };
        for entry in entries {
            let entry = entry.expect("directory entry");
            let path = entry.path();
            let meta = std::fs::symlink_metadata(&path).expect("lstat entry");
            let modified = meta.modified().expect("mtime");
            let is_dir = meta.is_dir();
            let contents = if meta.is_file() { bytes(&path) } else { Vec::new() };
            out.insert(path.strip_prefix(root).expect("relative").to_path_buf(), (is_dir, meta.len(), modified, contents));
            if is_dir {
                stack.push(path);
            }
        }
    }
    out
}

/// `admit` returned a storage; panics, naming what came back, otherwise.
pub(super) fn admitted(config: EstateConfiguration) -> SqliteStorage {
    match SqliteStorage::admit(config) {
        Ok(Some(storage)) => storage,
        Ok(None) => panic!("admit returned None for an existing estate file"),
        Err(e) => panic!("admit failed on an existing estate file: {e:?}"),
    }
}

/// `admit` returned `Ok(None)`; panics, naming what came back, otherwise.
pub(super) fn assert_admits_none(config: EstateConfiguration) {
    match SqliteStorage::admit(config) {
        Ok(None) => {}
        Ok(Some(storage)) => panic!(
            "admit returned a storage for an absent path (state {:?})",
            storage.admitted_file_state()
        ),
        Err(e) => panic!("admit on an absent path must return None, not fail: {e:?}"),
    }
}

/// Whether `result` is `Err(BackendError)`.
pub(super) fn is_backend_error<T>(result: &StorageResult<T>) -> bool {
    matches!(result, Err(StorageError::BackendError { .. }))
}

/// The text every refusal of an admitted, never-activated storage carries.
pub(super) const NOT_ACTIVATED_TEXT: &str = "admitted storage is not activated";

/// Whether `result` is `BackendError` naming the missing activation.
pub(super) fn is_not_activated<T>(result: &StorageResult<T>) -> bool {
    matches!(result, Err(StorageError::BackendError { underlying }) if underlying.contains(NOT_ACTIVATED_TEXT))
}

/// `S_IFMT`, the file-type mask of `st_mode` (the same value on macOS and
/// Linux), so the test reads the `lstat` type bits without a `libc` dependency.
#[cfg(unix)]
pub(super) const S_IFMT: u32 = 0o170000;

/// What `admit` returned, for a failure text (the storage carries no `Debug`).
pub(super) fn admit_outcome(result: &StorageResult<Option<SqliteStorage>>) -> String {
    match result {
        Ok(Some(storage)) => format!("Ok(Some(state {:?}))", storage.admitted_file_state()),
        Ok(None) => "Ok(None)".to_string(),
        Err(e) => format!("Err({e:?})"),
    }
}

/// For `config`, the `admit` result when it is NOT `InvalidConfiguration`, as
/// one failure line; no lines when `admit` refuses the configuration as it
/// should.
pub(super) fn not_refused_as_invalid_configuration(label: &str, config: EstateConfiguration) -> Vec<String> {
    match SqliteStorage::admit(config) {
        Err(StorageError::InvalidConfiguration { .. }) => Vec::new(),
        result => vec![format!("{label}: admit returned {}", admit_outcome(&result))],
    }
}

/// The length of the file at `path`, 0 when it cannot be read.
#[cfg(feature = "test-support")]
pub(super) fn file_len(path: &Path) -> u64 {
    std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0)
}
