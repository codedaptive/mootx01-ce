//! Over 150 lines: `SqliteStorage::new`, one function that reads in one pass.

use super::*;

impl SqliteStorage {
    pub fn new(mut config: EstateConfiguration) -> StorageResult<Self> {
        let (path, busy) = sqlite_backend_of(&config)?;
        // Create the parent directory before opening. SQLite (via rusqlite's
        // SQLITE_OPEN_CREATE) creates the database FILE if absent but never its
        // parent directories; a path whose folder hasn't been provisioned (e.g.
        // the moot-mgr stats store on a fresh Windows install) would fail to open.
        // Parent directories are created first so both ports accept the same paths.
        // A parent-less or empty path (e.g. ":memory:") is left untouched.
        if let Some(parent) = std::path::Path::new(&path).parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| StorageError::BackendError {
                    underlying: format!("sqlite open: create parent dir {parent:?}: {e}"),
                })?;
            }
        }
        // ─── Estate DB file symlink refusal + private-mode creation ───
        //
        // A symlink pre-planted at the DB path (e.g. pointing at /etc/passwd)
        // would cause SQLite to open and write arbitrary files. Reject before
        // opening when the path is a real filesystem location (skip for
        // ":memory:" / empty paths which are in-process only).
        //
        // For EXISTING paths: `symlink_metadata` (lstat) resolves only one
        // level — if the result is a symlink rather than a regular file, refuse.
        //
        // For NEW paths (no file at the DB path): `sqlite_open_v2` (via
        // rusqlite's SQLITE_OPEN_CREATE) creates the file. After the open
        // succeeds, `set_permissions(0o600)` locks it to owner-read/write only.
        // This is best-effort: the open+permission window is not atomic (unlike
        // the O_EXCL path for db.key), but the estate DB is typically created in
        // a user-owned directory already inaccessible to other users, so the
        // residual race is low-risk. The key invariant is: a database that
        // already exists as a symlink is refused (the symlink-attack vector).
        //
        // On Windows, symlinks require elevated privileges and are uncommon;
        // the check is skipped there (platform guard below), matching the
        // db.key pattern.
        let db_is_in_memory = path.is_empty() || path == ":memory:";
        let (db_existed_before_open, db_is_regular_file) = if !db_is_in_memory {
            match lstat_refusing_symlink(&path)? {
                Ok(meta) => (true, meta.is_file()), // something exists, normal open
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (false, false), // new file
                Err(e) => {
                    return Err(StorageError::BackendError {
                        underlying: format!("sqlite open: stat {path:?}: {e}"),
                    });
                }
            }
        } else {
            (true, false) // in-memory: skip all file-mode logic
        };

        config.encryption_config.full_database_key_hex()?;
        let mut encryption_pending = false;
        let classifies = !db_is_in_memory && !config.encryption_config.uses_row_crypto();
        let (early_conn, init_refusal) = match (classifies && db_is_regular_file)
            .then(|| crate::sqlite_open_v2(&path, rusqlite::OpenFlags::default()))
        {
            Some(Ok(opened)) => (opened.ok(), None),
            Some(Err(refusal)) => (None, Some(refusal)),
            None => (None, None),
        };
        if classifies {
            let configured = config.encryption_config.full_database_key().map(<[u8]>::to_vec);
            let state = crate::estate_file_state_through::estate_file_state_through(
                std::path::Path::new(&path),
                || match init_refusal {
                    Some(refusal) => Err(refusal),
                    None => Ok(early_conn.as_ref()),
                },
            );
            let decision = if config.encryption_config.mode == crate::EncryptionMode::Off {
                crate::encryption::decide_off_file_key(std::path::Path::new(&path), state)?
            } else {
                crate::encryption::decide_file_key(
                    std::path::Path::new(&path),
                    state,
                    configured.as_deref(),
                    config.install_key_backup.as_ref(),
                )?
            };
            match decision {
                crate::encryption::FileKeyDecision::Keyed(key) => {
                    if configured.is_none() {
                        config.encryption_config = EstateEncryptionConfig::full_database_with_key(key);
                    }
                }
                crate::encryption::FileKeyDecision::Plaintext { pending } => {
                    encryption_pending = pending;
                    if configured.is_some() {
                        config.encryption_config = EstateEncryptionConfig::plaintext();
                    }
                }
            }
        }
        // Row encryption skips `decide_file_key`, so the orphan guard runs here
        // for it (R-93). It runs before `sqlite_open_v2`, so a refused open
        // creates no file.
        if !db_is_in_memory && config.encryption_config.uses_row_crypto() {
            crate::encryption::refuse_pre_encryption_orphan(std::path::Path::new(&path))?;
        }
        // The key literal is checked before the open below (which may create the
        // file) and before any key or SQL reaches an early connection, so a
        // refused key writes nothing, and creates a file only when one vanished
        // between the `lstat` above and the early open.
        let key_literal =
            crate::encryption::raw_key_hex_literal(config.encryption_config.full_database_key_hex()?.as_deref())?;
        let conn = match early_conn {
            Some(conn) => conn,
            None => crate::sqlite_open_v2(&path, rusqlite::OpenFlags::default())?
                .map_err(|e| StorageError::BackendError {
                    underlying: format!("sqlite open: {e}"),
                })?,
        };
        disable_double_quoted_strings(&conn)?;

        // After a successful open of a NEW database file, lock down permissions
        // to owner-read/write (0600) so that other OS users cannot read the
        // estate. WAL sidecar files (-wal, -shm) are created by SQLite after
        // the first write; they inherit the directory's umask, not the DB file's
        // mode. This call is best-effort (permissions may not be settable on all
        // filesystems) — errors are logged but do not fail the open.
        #[cfg(unix)]
        if !db_is_in_memory && !db_existed_before_open {
            use std::os::unix::fs::PermissionsExt as _;
            let perms = std::fs::Permissions::from_mode(0o600);
            if let Err(e) = std::fs::set_permissions(&path, perms) {
                eprintln!(
                    "[persistence_kit] WARNING: could not set 0600 on new database \
                     file {:?}: {}. Estate may be readable by other OS users.",
                    path, e
                );
            }
        }
        apply_whole_file_key(&conn, key_literal.as_deref())?;
        conn.busy_timeout(busy_timeout_of(busy)).map_err(busy_timeout_failure)?;
        run_deferred_setup(&conn, config.sqlite_synchronous)?;
        apply_cache_and_temp_store(&conn, &config)?;
        assemble_storage(config, encryption_pending, conn, OpenPhase::Ordinary)
    }
}
