//! `attach_with_install_key`: ATTACH a database file keyed the way an open of it would be.

use std::path::Path;

use super::raw_key_hex_literal::raw_key_literal;
use super::refusal::refusal;
use super::{decide_file_key, estate_encryption_error, FileKeyDecision, InstallKeyBackup};
use crate::estate_file_state_through::estate_file_state_through;
use crate::open_flags_without_create::open_flags_without_create;

/// ATTACH the database file at `shard_path` to `conn` as `alias`, keyed the
/// way an open of that file would be (the file decides; see
/// `decide_file_key`), with the key applied inside the kit (ingest
/// best-practices EXT-4: key application never leaks to app code). An
/// encrypted file, or a new one beside an install key, is attached
/// `KEY "x'<hex>'"`; a plaintext file, or a new one with no install key,
/// `KEY ''`. A custody failure is an `Err`, never a keyless attach of an
/// encrypted file. An absent or zero-byte file whose `<path>.pre-encryption` aside
/// holds an estate is an `Err` carrying the R-93 guard text (R-123 for the
/// zero-byte case): nothing is attached and no file is created. A zero-byte file
/// that was already there is left as it was. Immediately after a keyed ATTACH,
/// an inactive or unreadable cipher status on `alias` detaches that alias and
/// returns `SQLITE_CANTOPEN` carrying the cipher-check text.
///
/// A symbolic link at `shard_path` is refused first, with the ordinary
/// constructors' I-29 refusal (SPEC I-29), before classification, custody and
/// the R-93 guard: no connection is opened on a link.
///
/// The shard is classified with no descriptor of this helper's: a regular file
/// is read through a short-lived connection on `shard_path`,
/// opened without create and dropped before the ATTACH. That connection runs no
/// SQL and takes no key, so its close releases no lock another connection in
/// this process holds on the shard (`estate_file_state_through`).
///
/// `backup` is the install key's backup location, as for
/// `apply_install_encryption_to_conn_with_backup` (ruling R-40).
///
/// For a connection the caller owns on a file that is not an open estate. An
/// estate's own shards merge with `Storage::merge_shard`, which attaches under
/// the estate configuration's key (PERSISTENCEKIT_SPEC B-29). The path is
/// BOUND (never interpolated); the alias is validated to a bare identifier
/// before interpolation, and the key literal is hex. Callers attach outside
/// any transaction, then open their merge transaction, then DETACH after
/// commit: SQLite accepts an ATTACH inside an open transaction but cannot
/// DETACH it until that transaction ends.
pub fn attach_with_install_key(
    conn: &rusqlite::Connection,
    shard_path: &str,
    alias: &str,
    backup: &InstallKeyBackup,
) -> Result<(), rusqlite::Error> {
    // Alias whitelist: SQL identifier charset only (it is interpolated).
    if alias.is_empty()
        || !alias.chars().next().map(|c| c.is_ascii_alphabetic() || c == '_').unwrap_or(false)
        || !alias.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err(rusqlite::Error::InvalidParameterName(format!(
            "attach alias must be a bare SQL identifier, got {alias:?}"
        )));
    }
    let _ = crate::sqlite::lstat_refusing_symlink(shard_path).map_err(refusal)?;
    let path = Path::new(shard_path);
    let state = estate_file_state_through(path, || {
        Ok(crate::sqlite_open_v2(shard_path, open_flags_without_create())?.ok())
    });
    match decide_file_key(path, state, None, Some(backup)).map_err(refusal)? {
        FileKeyDecision::Keyed(key) => {
            let key_literal = raw_key_literal(&key).map_err(refusal)?;
            conn.execute(
                &format!("ATTACH DATABASE ?1 AS {alias} KEY {key_literal}"),
                rusqlite::params![shard_path],
            )?;
            if let Err(error) = estate_encryption::require_cipher_active(conn, alias).map_err(estate_encryption_error) {
                let _ = conn.execute_batch(&format!("DETACH DATABASE {alias}"));
                return Err(refusal(error));
            }
            Ok(())
        }
        FileKeyDecision::Plaintext { .. } => conn.execute(
            &format!("ATTACH DATABASE ?1 AS {alias} KEY ''"),
            rusqlite::params![shard_path],
        ).map(|_| ()),
    }
}
