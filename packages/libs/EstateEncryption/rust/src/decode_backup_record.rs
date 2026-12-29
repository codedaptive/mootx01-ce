//! Decodes a backup record's raw bytes for a key directory.

use crate::{install_key_phrase, BackupRecord, INSTALL_KEY_BYTE_COUNT};

/// Decode a record's raw bytes for `directory_path`. Anything that is not
/// exactly 32 key bytes followed by this directory's path is another
/// directory's record (or a truncated one) and is `Unusable`: never taken as
/// this directory's key, and never overwritten.
pub(crate) fn decode_backup_record(raw: &[u8], directory_path: &str) -> BackupRecord {
    if raw.len() < INSTALL_KEY_BYTE_COUNT {
        BackupRecord::Unusable(install_key_phrase::record_short(raw.len()))
    } else if &raw[INSTALL_KEY_BYTE_COUNT..] == directory_path.as_bytes() {
        BackupRecord::Present(raw[..INSTALL_KEY_BYTE_COUNT].to_vec())
    } else {
        BackupRecord::Unusable(install_key_phrase::RECORD_FOREIGN.to_string())
    }
}
