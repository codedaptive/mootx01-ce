//! The admission member of `SqliteStorage`: `admit`, with the whole step list
//! of PERSISTENCEKIT_SPEC B-35 in its doc comment. The members that follow an
//! admission (`with_open_step_hook`, `admitted_file_state`, `activate`) are in
//! `sqlite_storage_activation.rs`.

use super::admission_pass::{admission_pass, AdmissionPass, ADMISSION_PASSES};
use super::file_backend_of::file_backend_of;
use crate::sqlite::SqliteStorage;
use crate::{EstateConfiguration, StorageError, StorageResult};

impl SqliteStorage {
    /// Open an EXISTING estate file for admission (PERSISTENCEKIT_SPEC B-35).
    /// `Ok(None)` when nothing is at the path (no file, or no parent
    /// directory, or a directory at the path).
    ///
    /// In order:
    /// 1. The backend must be SQLite with an estate file path. Any other
    ///    backend, `""`, `":memory:"`, a path whose final component is
    ///    `":memory:"`, and a SQLite URI (`file:`) are `InvalidConfiguration`.
    /// 2. The read-only guards: the configured key's form, the symlink refusal
    ///    on the final component (I-29), R-55 (a zero-length file with other
    ///    links), and the R-93 pre-encryption orphan guard.
    /// 3. `lstat` the path; nothing there is `Ok(None)`. A zero-length main
    ///    file beside a `-wal` that is not absent or empty is
    ///    `BackendUnavailable` here, before anything is opened: that `-wal` can
    ///    hold committed transactions the main file lacks, and SQLite deletes
    ///    the `-wal` of a zero-page database on its first read (`query_only`
    ///    does not stop it). Nothing is changed.
    /// 4. Open read-write WITHOUT create; a file that vanished since step 3 is
    ///    `Ok(None)`. Then double-quoted strings off,
    ///    `SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE` on, and the busy timeout, all
    ///    through the C API, so no SQL has run.
    /// 5. Classify the file for the key decision from `lstat` records and the
    ///    raw header read through the connection's own descriptor (no
    ///    descriptor of the admission's own is opened on the file, so no lock
    ///    this process holds on it is released).
    /// 6. The step 3 zero-length-main / `-wal` check again, by `lstat`, before
    ///    the key decision, so a `-wal` written since then never reaches the
    ///    first read (`BackendUnavailable`, the same text; the connection
    ///    closes with no SQL run).
    /// 7. The key decision, LOAD-ONLY: the configured key, or the install key
    ///    read with EstateEncryption's `read_install_key`. An install key that
    ///    is needed and cannot be read is `BackendUnavailable` naming
    ///    `<dir>/db.key`; the admission never restores or mints a key. Then
    ///    `PRAGMA key` (the first SQL) and the cipher check when keyed, then
    ///    `PRAGMA query_only = 1`.
    /// 8. Classify under a shared lock (`BEGIN`, read `sqlite_schema`,
    ///    `page_count` and `journal_mode`, `COMMIT`). When the class disagrees
    ///    with the file the key was decided for, the connection closes (no
    ///    checkpoint) and the admission restarts once from step 2; a second
    ///    disagreement is `BackendError` "estate at <path> changed during
    ///    admission".
    ///
    /// Nothing is created, chmodded or written: no `journal_mode=WAL`,
    /// `synchronous`, `journal_size_limit`, `foreign_keys`, `mmap_size`, DDL or
    /// ledger, and none of the configured `cache_size` or `temp_store` PRAGMAs.
    /// Every read works. Every write, including no-op writes and transaction brackets,
    /// explicitly refuses with `BackendError` until `activate`, before any SQL:
    /// "<step>: admitted storage is not activated; call activate()".
    /// `query_only` also stays on until activation.
    ///
    /// Dropping the storage before `activate` does not checkpoint: the main
    /// file and any existing `-wal` stay byte-identical (an empty `-wal` and a
    /// `-shm` may appear beside a WAL estate). A hot `-journal` left by a
    /// crashed writer is rolled back by the first read, as on any open.
    pub fn admit(config: EstateConfiguration) -> StorageResult<Option<SqliteStorage>> {
        let (path, busy) = file_backend_of(&config)?;
        for _ in 0..ADMISSION_PASSES {
            match admission_pass(&config, &path, busy)? {
                AdmissionPass::Nothing => return Ok(None),
                AdmissionPass::Admitted(storage) => return Ok(Some(storage)),
                AdmissionPass::Changed => continue,
            }
        }
        Err(StorageError::BackendError {
            underlying: format!("estate at {path} changed during admission"),
        })
    }
}
