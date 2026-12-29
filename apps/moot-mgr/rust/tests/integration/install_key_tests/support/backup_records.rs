// The backup-record checks: the records in a backup folder, the one record, and its key bytes.

use std::path::{Path, PathBuf};

/// The entries in a backup folder, sorted. A missing folder holds none: the
/// folder form creates nothing on a read.
pub(crate) fn record_files(folder: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = match std::fs::read_dir(folder) {
        Ok(entries) => entries.map(|e| e.expect("read the backup folder").path()).collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => panic!("read the backup folder {}: {e}", folder.display()),
    };
    files.sort();
    files
}

/// The one backup record in `folder`. A key directory has exactly one (K-5 (docs/reference/ESTATEENCRYPTION_SPEC.md §8.1)).
pub(crate) fn only_record(folder: &Path) -> PathBuf {
    let mut records = record_files(folder);
    assert_eq!(
        records.len(),
        1,
        "one backup record per key directory in {}, found {records:?}",
        folder.display()
    );
    records.remove(0)
}

/// One backup record exists, and it begins with the key bytes. The record is
/// the key followed by the directory path, so the key is its first 32 bytes.
pub(crate) fn assert_backup_holds(folder: &Path, key: &[u8]) {
    let record = std::fs::read(only_record(folder)).expect("read the backup record");
    assert!(
        record.len() >= key.len() && &record[..key.len()] == key,
        "the backup record must begin with the key"
    );
}
