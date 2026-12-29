//! `apply_install_encryption_to_conn_with_backup`: key a raw connection the way an open keys its own.

use std::path::Path;

use super::raw_key_hex_literal::raw_key_literal;
use super::refusal::refusal;
use super::{decide_file_key, estate_encryption_error, key_pragma_failure, FileKeyDecision, InstallKeyBackup};
use crate::estate_file_state_through::estate_file_state_through;

/// Key a raw `rusqlite::Connection` on the file at `db_path`, the way
/// `SqliteStorage::new` keys its own (the file decides; see
/// `decide_file_key`). For a connection the caller owns on a file that is not
/// open through a `SqliteStorage` and is not a shard, such as a file the
/// installer opens directly. Call it immediately after `sqlite_open_v2`:
/// `PRAGMA key` must be the first statement on a connection to an encrypted
/// database.
///
/// A symbolic link at `db_path` is refused first, with the ordinary
/// constructors' I-29 refusal (SPEC I-29), before classification, custody and
/// the R-93 guard. That refusal runs inside this helper, after the caller's own
/// `sqlite_open_v2`, which follows a link and creates a missing target; a caller
/// that must not touch a link's target checks for a link itself before opening.
///
/// `backup` is where `load_install_key` keeps the install key's backup record:
/// `InstallKeyBackup::platform_default()` in product code, a folder inside the
/// scratch directory in a test or harness (ruling R-40).
///
/// A plaintext file, or a new file with no install key, gets no key. A new
/// file beside an install key and an encrypted file are keyed with the
/// install key. Any custody failure (no key and no backup, a malformed key
/// with no backup, a link at the key path) and the R-55 and R-93 refusals are an
/// `Err` carrying the fix-it text: never a silent keyless open. Immediately
/// after keying, an inactive or unreadable cipher status on `main` returns
/// `SQLITE_CANTOPEN` carrying the cipher-check text, before any other statement.
///
/// The file is classified through `conn`'s own descriptor
/// (`estate_file_state_through`), never one of this helper's: closing one would
/// release every POSIX lock this process holds on the file.
///
/// This helper runs the R-93 pre-encryption orphan guard through
/// `decide_file_key`, so an orphaned estate is refused with the guard text. The
/// caller's `sqlite_open_v2` has already created the file before this runs, so
/// the file classifies as zero bytes (the `Empty` arm) and not as absent. An aside beside that zero-byte file refuses the call (R-123). The
/// zero-byte file the caller's open created stays on disk after the refusal: this
/// helper does not remove it. A caller that opens a raw connection must call
/// `persistence_kit::encryption::check_pre_encryption_orphan` on the path before
/// `sqlite_open_v2`: its `Err` carries the R-93 guard text, and nothing is created.
///
/// A kit that writes an open estate's file goes through that estate's
/// `SqliteStorage` (shards merge with `Storage::merge_shard`): a second raw
/// connection on the estate file is invisible to the storage's foreign-write
/// gate, and its transactions can hold the write lock past the storage
/// connection's busy timeout.
pub fn apply_install_encryption_to_conn_with_backup(
    conn: &rusqlite::Connection,
    db_path: &str,
    backup: &InstallKeyBackup,
) -> Result<(), rusqlite::Error> {
    // In-memory databases have no file and are never keyed.
    if db_path == ":memory:" || db_path.is_empty() {
        return Ok(());
    }
    // Only the link refusal matters here: an absent or unreadable entry is the
    // classifier's to judge.
    let _ = crate::sqlite::lstat_refusing_symlink(db_path).map_err(refusal)?;
    let path = Path::new(db_path);
    let state = estate_file_state_through(path, || Ok(Some(conn)));
    match decide_file_key(path, state, None, Some(backup)).map_err(refusal)? {
        FileKeyDecision::Keyed(key) => {
            conn.execute_batch(&format!("PRAGMA key = {};", raw_key_literal(&key).map_err(refusal)?))
                .map_err(|error| {
                    let message = key_pragma_failure("install: ", &error);
                    match error {
                        rusqlite::Error::SqliteFailure(code, _) => rusqlite::Error::SqliteFailure(code, Some(message)),
                        other => other,
                    }
                })?;
            estate_encryption::require_cipher_active(conn, "main")
                .map_err(estate_encryption_error)
                .map_err(refusal)
        }
        FileKeyDecision::Plaintext { .. } => Ok(()),
    }
}
