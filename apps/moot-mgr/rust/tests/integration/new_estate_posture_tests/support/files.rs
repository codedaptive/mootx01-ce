// The estate files and the key in the estates directory, and the backup record folder.

use std::path::{Path, PathBuf};

use persistence_kit::install_key_path;

use super::SQLITE_MAGIC;

/// The file the admin plane gives an estate: `<estates-dir>/<file id>.sqlite`.
pub(crate) fn estate_file(estates: &Path, file_id: &str) -> PathBuf {
    estates.join(format!("{file_id}.sqlite"))
}

/// The file ids of the estate files directly in `estates`, sorted: the `.sqlite` files whose stem
/// is a uuid. A provision can also write a `<file id>.queue.sqlite` sidecar, which is not an estate
/// file. A missing directory holds none.
pub(crate) fn estate_file_ids(estates: &Path) -> Vec<String> {
    let mut ids: Vec<String> = match std::fs::read_dir(estates) {
        Ok(entries) => entries
            .filter_map(|e| {
                let name = e.expect("read the estates directory").file_name().into_string().ok()?;
                let stem = name.strip_suffix(".sqlite")?;
                uuid::Uuid::parse_str(stem).ok().map(|_| stem.to_string())
            })
            .collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => panic!("read the estates directory {}: {e}", estates.display()),
    };
    ids.sort();
    ids
}

pub(crate) fn read_bytes(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The estate file is ciphertext: its first 16 bytes are not the plaintext SQLite header.
pub(crate) fn assert_ciphertext(path: &Path) {
    let bytes = read_bytes(path);
    assert!(bytes.len() >= 16, "{} holds data", path.display());
    assert_ne!(&bytes[..16], SQLITE_MAGIC, "{} is plaintext, not ciphertext", path.display());
}

/// The estate file is plaintext SQLite: its first 16 bytes are the SQLite header.
pub(crate) fn assert_plaintext(path: &Path) {
    let bytes = read_bytes(path);
    assert!(bytes.len() >= 16, "{} holds data", path.display());
    assert_eq!(&bytes[..16], SQLITE_MAGIC, "{} is not plaintext SQLite", path.display());
}

/// The estates directory's key file is a regular file of 32 bytes.
pub(crate) fn assert_directory_key(estates: &Path) {
    let path = install_key_path(estates);
    let meta = std::fs::symlink_metadata(&path)
        .unwrap_or_else(|e| panic!("the key file {} must exist: {e}", path.display()));
    assert!(meta.file_type().is_file(), "{} must be a regular file", path.display());
    assert_eq!(read_bytes(&path).len(), 32, "the install key is 32 bytes");
}

/// Nothing sits at the key path: no file, no link, no directory.
pub(crate) fn assert_no_directory_key(estates: &Path) {
    let path = install_key_path(estates);
    assert_eq!(
        std::fs::symlink_metadata(&path).err().map(|e| e.kind()),
        Some(std::io::ErrorKind::NotFound),
        "no key may be written at {}",
        path.display()
    );
}

/// The backup record folder. Its entries, sorted. A missing folder holds none.
pub(crate) fn backup_records(folder: &Path) -> Vec<PathBuf> {
    let mut records: Vec<PathBuf> = match std::fs::read_dir(folder) {
        Ok(entries) => entries.map(|e| e.expect("read the backup folder").path()).collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => panic!("read the backup folder {}: {e}", folder.display()),
    };
    records.sort();
    records
}
