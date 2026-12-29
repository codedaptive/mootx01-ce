//! A bulk-import worker's shard database, and its `create`.

use super::*;

/// A bulk-import worker's private shard database: create, run the shard's DDL,
/// bulk-insert, close, then the estate merges it with `Storage::merge_shard`.
///
/// KEY DISCIPLINE: the shard is keyed with the estate configuration's
/// whole-file key, the key `merge_shard` attaches it under, so a shard
/// always decrypts in the merge: an explicit FullDatabase key, or the install
/// `db.key` an estate adopted at open (pass the open storage's
/// `configuration()`, which carries the adopted key). A plaintext estate's
/// shard is plaintext. The key never leaves the kit.
///
/// Single-use with exclusive-create semantics: `create` fails if a file
/// already exists at the path rather than deleting or reusing it, so a
/// concurrent import's live shard is never destroyed. A crashed import's
/// stale shards are the importer's to sweep, under its own lease.
pub struct SqliteShard {
    pub(super) conn: Connection,
    pub(super) path: String,
}

impl SqliteShard {
    /// Create a fresh shard at `path`, keyed as `configuration` keys its
    /// estate. Fails with `BackendError` if a file already exists there, and
    /// with `InvalidConfiguration` without claiming the name when the
    /// configured key is not 32 bytes (`raw_key_hex_literal`). Fails with
    /// `BackendError` carrying the R-93 guard text, creating nothing, when
    /// `<path>.pre-encryption` holds an estate and `path` is absent or zero bytes
    /// (R-123). After keying, an inactive or unreadable cipher status on `main`
    /// returns `BackendError` carrying the cipher-check text before any write;
    /// the claimed shard file remains zero bytes.
    pub fn create(path: &str, configuration: &EstateConfiguration) -> StorageResult<SqliteShard> {
        // The key is read, and refused when malformed, before the name is
        // claimed, so a refused shard leaves no file behind.
        let key_hex = configuration.encryption_config.full_database_key_hex()?;
        let key_literal = crate::encryption::raw_key_hex_literal(key_hex.as_deref())?;
        // The pre-encryption orphan guard (R-93, ESTATEENCRYPTION § 4.1) runs
        // before the name is claimed: a missing or zero-byte shard beside an
        // orphaned estate aside is refused. The claim below would otherwise create
        // an empty file at a missing name, or fail on a zero-byte one with a
        // different error (R-123).
        crate::encryption::refuse_pre_encryption_orphan(std::path::Path::new(path))?;
        // Claim the name atomically (O_EXCL). SQLite treats the resulting
        // empty file as a fresh database. Owner-only (0600) from the start, as
        // a new estate file is (see `SqliteStorage::new`): a plaintext
        // estate's shard holds user content until the merge removes it.
        let mut claim = std::fs::OpenOptions::new();
        claim.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt as _;
            claim.mode(0o600);
        }
        claim
            .open(path)
            .map_err(|e| StorageError::BackendError { underlying: format!("shard create {path}: {e}") })?;
        let conn = crate::sqlite_open_v2(path, rusqlite::OpenFlags::default())?
            .map_err(|e| StorageError::BackendError { underlying: format!("shard open: {e}") })?;
        // S-44 / I-1: a stale declared column must fail with "no such column"
        // (BackendError, like PostgreSQL 42703), never read as its own name.
        // db_config does not execute SQL, so PRAGMA key remains first.
        conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DQS_DML, false)
            .map_err(|e| map_sql_err(e, "<shard config>"))?;
        conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DQS_DDL, false)
            .map_err(|e| map_sql_err(e, "<shard config>"))?;
        // The key must be the first statement on the connection, as for the
        // estate's own connection (see `SqliteStorage::new`).
        if let Some(key_literal) = key_literal {
            conn.execute_batch(&format!("PRAGMA key = {key_literal};"))
                .map_err(|e| StorageError::BackendError {
                    underlying: crate::encryption::key_pragma_failure("", &e),
                })?;
            estate_encryption::require_cipher_active(&conn, "main")
                .map_err(|e| StorageError::BackendError { underlying: e.to_string() })?;
        }
        conn.busy_timeout(Duration::from_secs(5)).map_err(busy_timeout_failure)?;
        let shard_pragma_error = |e: rusqlite::Error| StorageError::BackendError { underlying: format!("shard pragmas: {e}") };
        let reported: String = conn
            .query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))
            .map_err(shard_pragma_error)?;
        require_wal_journal_mode(&reported, conn.path().is_some_and(|p| !p.is_empty()))?;
        apply_synchronous(&conn, configuration.sqlite_synchronous)?;
        conn.execute_batch(&format!(
            "PRAGMA journal_size_limit={JOURNAL_SIZE_LIMIT_BYTES}; PRAGMA foreign_keys=ON;"
        ))
        .map_err(shard_pragma_error)?;
        apply_cache_and_temp_store(&conn, configuration)?;
        Ok(SqliteShard { conn, path: path.to_string() })
    }
}
