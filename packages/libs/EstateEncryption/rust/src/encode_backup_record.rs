//! Encodes a backup record: the key bytes, then the directory path.

pub(crate) fn encode_backup_record(key: &[u8], directory_path: &str) -> Vec<u8> {
    let mut record = Vec::with_capacity(key.len() + directory_path.len());
    record.extend_from_slice(key);
    record.extend_from_slice(directory_path.as_bytes());
    record
}
