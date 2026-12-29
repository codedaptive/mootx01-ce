//! The lowest entry in a directory that shows an encrypted estate (R-78).

use crate::{
    detect_estate_file_state, manifest_records_encrypted, scan_directory, EstateFileState,
    MigrationError, MigrationResult, ESTATE_DATABASE_SUFFIX, ESTATE_MANIFEST_NAME,
};
use std::path::Path;

/// The lowest entry in `directory` by raw name bytes that shows an encrypted
/// estate, or `None` (R-78, SPEC § 8.6 step 3). Two kinds of entry are
/// evidence, and every other entry is skipped unread:
///
/// - (a) `estate.json`, the estate manifest, when its top-level `encryption`
///   member is the string `"encrypted"` (`manifest_records_encrypted`). A
///   manifest that cannot be read is an `InstallKeyUnavailable` error, never
///   taken as "not encrypted". Its in-memory connection opens through
///   `sqlite_open_v2`; an initialization refusal propagates unchanged.
/// - (b) an estate database, a name ending `.sqlite` (`ESTATE_DATABASE_SUFFIX`,
///   matched case-sensitively by raw bytes), that `detect_estate_file_state`
///   classifies `Ciphertext`. A subdirectory reads `Absent` and an empty file
///   `Empty`; neither blocks.
///
/// Only the direct entries are scanned: an estate in a subdirectory keeps its
/// own `db.key` beside it. A directory that does not exist holds nothing, so the
/// result is `None`. Any other listing failure, opening the directory or reading
/// one of its entries, is `InstallKeyUnavailable` with `path` set to `directory`
/// and detail `list the key directory: <os error>`, so a create never proceeds on
/// a directory it could not read.
///
/// The function is public and always compiled, with or without the
/// `harness-keyfile` feature. A caller outside this crate that mints an install
/// key must call it rather than copy the scan. PersistenceKit's
/// `ensure_install_key` calls it after a failed read, and `create_install_key`
/// in this crate calls it before it mints. A copy drifts from this one, and then
/// the refusal depends on which copy ran.
///
/// Windows: `read_no_follow` makes only a plain open there, with no `O_NOFOLLOW`
/// and no identity check. The manifest read therefore relies on the
/// `symlink_metadata` regular-file check that runs before it. A link swapped in
/// between that check and the open is not caught on Windows. This is the current
/// behaviour, documented here and not changed.
pub fn encrypted_estate_in(directory: &Path) -> MigrationResult<Option<String>> {
    let scan = scan_directory(directory);
    let unavailable = |detail: String| MigrationError::InstallKeyUnavailable {
        path: directory.display().to_string(),
        detail,
    };
    let entries = match std::fs::read_dir(scan) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(unavailable(format!("list the key directory: {e}"))),
    };
    let mut candidates = Vec::new();
    for entry in entries {
        let name = entry
            .map_err(|e| unavailable(format!("list the key directory: {e}")))?
            .file_name();
        // `as_encoded_bytes` is the raw name on unix; on Windows it is WTF-8,
        // which equals UTF-8 for every name that is valid Unicode.
        let bytes = name.as_encoded_bytes();
        if bytes == ESTATE_MANIFEST_NAME.as_bytes() || bytes.ends_with(ESTATE_DATABASE_SUFFIX) {
            candidates.push(name);
        }
    }
    // Sorted so the estate named is the lowest by raw name bytes, whatever
    // order the listing returned, and the same in both ports.
    candidates.sort_by(|a, b| a.as_encoded_bytes().cmp(b.as_encoded_bytes()));
    for name in candidates {
        let path = scan.join(&name);
        let blocks = if name.as_encoded_bytes() == ESTATE_MANIFEST_NAME.as_bytes() {
            manifest_records_encrypted(&path, directory)?
        } else {
            detect_estate_file_state(&path) == EstateFileState::Ciphertext
        };
        if blocks {
            return Ok(Some(name.to_string_lossy().into_owned()));
        }
    }
    Ok(None)
}
