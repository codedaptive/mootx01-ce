use std::path::Path;

use super::classify_under_shared_lock::classify_under_shared_lock;
use super::configure_held_connection::configure_held_connection;
use super::file_state_through::file_state_through;
use super::open_without_create::{names_nothing, open_without_create};
use super::refuse_before_open::refuse_before_open;
#[cfg(any(test, feature = "test-support"))]
use super::sqlite_open_step::{at_open_step, SqliteOpenStep};
use super::zero_length_main_beside_wal_data::{zero_length_main_beside_wal_data, zero_length_main_beside_wal_refusal};
use super::{OpenPhase, SqliteEstateFileState};
use crate::encryption::FileKeyDecision;
use crate::sqlite::{apply_whole_file_key, assemble_storage, map_sql_err, SqliteStorage};
use crate::{EstateConfiguration, EstateEncryptionConfig, StorageError, StorageResult};
use estate_encryption::EstateFileState;

/// How many times the admission open classifies before a file that keeps
/// changing under it is refused: the first pass, and one restart when the file
/// changed between the key decision and the shared lock.
pub(super) const ADMISSION_PASSES: usize = 2;

/// What one admission pass found.
pub(super) enum AdmissionPass {
    /// Nothing is at the path.
    Nothing,
    /// The file changed between the key decision and the shared lock.
    Changed,
    /// The file is admitted.
    Admitted(SqliteStorage),
}

/// One admission pass, steps 2 to 8 of `SqliteStorage::admit`.
pub(super) fn admission_pass(config: &EstateConfiguration, path: &str, busy: f64) -> StorageResult<AdmissionPass> {
    let file = Path::new(path);
    refuse_before_open(config, path)?;
    match file.symlink_metadata() {
        // A directory at the estate path is no estate (the classifier reads it
        // as absent).
        Ok(meta) if meta.is_dir() => return Ok(AdmissionPass::Nothing),
        Ok(_) => {}
        Err(e) if names_nothing(&e) => return Ok(AdmissionPass::Nothing),
        Err(e) => {
            return Err(StorageError::BackendError {
                underlying: format!("admission: stat {path:?}: {e}"),
            })
        }
    }
    // Before any SQL, by `lstat` alone: the first read of a zero-page database
    // deletes its `-wal`, keyed or not and under `query_only` too, so a
    // zero-length main file beside a `-wal` that may hold committed
    // transactions is never opened. Every pass checks it here, and again
    // before the key decision and its first SQL.
    if zero_length_main_beside_wal_data(file) {
        return Err(zero_length_main_beside_wal_refusal(path));
    }
    // The connection opens before the key decision, so the file is classified
    // for it through this connection's own descriptor (`file_state_through`),
    // never through a descriptor of the admission's own: closing one would
    // release every POSIX lock this process holds on the file. The open creates nothing and
    // `configure_held_connection` runs no SQL, so nothing is read or written
    // before the key, and `PRAGMA key` stays the first SQL.
    let Some(conn) = open_without_create(path)? else {
        return Ok(AdmissionPass::Nothing);
    };
    configure_held_connection(&conn, busy)?;
    let decided_for = file_state_through(&conn, file);
    if decided_for == EstateFileState::Absent {
        return Ok(AdmissionPass::Nothing);
    }

    #[cfg(any(test, feature = "test-support"))]
    at_open_step(SqliteOpenStep::AdmissionBeforeFirstSql, file);
    // Again by `lstat` alone, before the key decision and then the first SQL,
    // as the Swift port's `admitOnce` does: a `-wal` written since the check
    // before the open must still stop the read that would delete it. Dropping
    // `conn` here runs no SQL and takes no lock, so nothing is changed.
    if zero_length_main_beside_wal_data(file) {
        return Err(zero_length_main_beside_wal_refusal(path));
    }

    let mut config = config.clone();
    let mut encryption_pending = false;
    if !config.encryption_config.uses_row_crypto() {
        let configured = config.encryption_config.full_database_key().map(<[u8]>::to_vec);
        let decision = if config.encryption_config.mode == crate::EncryptionMode::Off {
            crate::encryption::decide_off_file_key(file, decided_for)?
        } else {
            crate::encryption::decide_admission_key(file, configured.as_deref(), decided_for)?
        };
        match decision {
            FileKeyDecision::Keyed(key) => {
                if configured.is_none() {
                    config.encryption_config = EstateEncryptionConfig::full_database_with_key(key);
                }
            }
            FileKeyDecision::Plaintext { pending } => {
                encryption_pending = pending;
                if configured.is_some() {
                    config.encryption_config = EstateEncryptionConfig::plaintext();
                }
            }
        }
    }
    let key_literal =
        crate::encryption::raw_key_hex_literal(config.encryption_config.full_database_key_hex()?.as_deref())?;

    apply_whole_file_key(&conn, key_literal.as_deref())?;
    conn.execute_batch("PRAGMA query_only = 1")
        .map_err(|e| map_sql_err(e, "<query_only>"))?;

    let found = match classify_under_shared_lock(&conn, key_literal.is_some()) {
        Ok(found) => found,
        Err(error) => {
            // A read that fails because the file is no longer what the key was
            // decided for (another writer keyed or initialized it) is a change,
            // not a fault; anything else is the error. Classified again
            // through this connection's descriptor, before it closes.
            let now = file_state_through(&conn, file);
            drop(conn);
            if now != decided_for {
                return Ok(AdmissionPass::Changed);
            }
            return Err(error);
        }
    };
    if !same_class(decided_for, found) {
        return Ok(AdmissionPass::Changed);
    }
    Ok(AdmissionPass::Admitted(assemble_storage(
        config,
        encryption_pending,
        conn,
        OpenPhase::Admitted(found),
    )?))
}

/// Whether the class found under the lock is the class the key was decided for.
fn same_class(decided_for: EstateFileState, found: SqliteEstateFileState) -> bool {
    matches!(
        (decided_for, found),
        (EstateFileState::Empty, SqliteEstateFileState::Empty)
            | (EstateFileState::Plaintext, SqliteEstateFileState::Plaintext { .. })
            | (EstateFileState::Ciphertext, SqliteEstateFileState::Ciphertext)
    )
}
