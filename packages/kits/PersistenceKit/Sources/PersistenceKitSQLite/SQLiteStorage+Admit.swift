// SQLiteStorage+Admit.swift
//
// The admission open on the SQLite backend
// (PERSISTENCEKIT_SPEC B-35; S-228, S-229).
//
// `admit(configuration:)` opens an EXISTING estate file and writes nothing to it:
// no file, directory or key is created, the journal mode is not changed, the
// close never checkpoints, and every write is refused until `activate()`. The
// main file and any existing `-wal` stay byte-identical. Two effects belong to
// SQLite's read, not to a write by the admission: on a WAL estate with no
// sidecars the read creates an empty `-wal` and a `-shm` (S-228 Q1), and a hot
// `-journal` left by a crashed rollback-mode writer is rolled back into the main
// file (crash recovery). The caller classifies the estate from the connection it
// then keeps.
//
// Admission classifies the file system by `lstat` before its first SQL
// statement. SQLite deletes the `-wal` of a database of zero pages on its first
// read (sqlite3.c `pagerOpenWalIfPresent`), and `query_only` does not stop that,
// so admission refuses a zero-length main file beside a `-wal` that is not empty
// (anything but absent or a zero-length regular file with one link).

import Foundation
import PersistenceKit

extension SQLiteStorage {

    /// Opens the EXISTING SQLite estate file the configuration names, for
    /// admission, and writes nothing. Returns nil when nothing is at the path.
    ///
    /// In order (PERSISTENCEKIT_SPEC B-35):
    /// 1. The backend must be `.sqlite` with a file path; another backend, an empty
    ///    path or `":memory:"` is refused with `invalidConfiguration`.
    /// 2. The read-only guards, in the ordinary open's order: the key literal check
    ///    (`invalidConfiguration`), the symlink refusal (I-29, final component), the
    ///    R-55 refusal of a zero-length file with other links
    ///    (`backendUnavailable`), and the R-93 pre-encryption orphan guard.
    /// 3. `lstat`: nothing there (`ENOENT`, or `ENOTDIR` under an absent parent)
    ///    returns nil; a directory at the path returns nil. No directory, file, key
    ///    or sidecar is created. A zero-length main file beside a `-wal` that is
    ///    not empty (by `lstat`, anything but absent or a zero-length regular file
    ///    with one link: a non-zero length, a symbolic link, a second hard link) is
    ///    refused with `backendUnavailable`,
    ///    without opening it: SQLite deletes the `-wal` of a zero-page database on
    ///    its first read, and `query_only` does not stop that. The same check runs
    ///    again just before the first SQL (step 6), and on the restart pass.
    /// 4. Opens read-write WITHOUT `SQLITE_OPEN_CREATE` through `SQLiteOpen`
    ///    (R-261); a file that vanished since step 3 returns nil. Then, through the
    ///    C API and with no SQL: double-quoted strings off,
    ///    `SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE` set, the busy timeout through
    ///    `sqlite3_busy_timeout`.
    /// 5. The key, as the ordinary open decides it for the state the file has,
    ///    classified through this connection's own descriptor (`lstat` records, the
    ///    file length and the first 16 bytes read through the connection's VFS
    ///    file; no second descriptor, whose close would drop this process's locks
    ///    on the file): plaintext opens without a key (pending encryption when one
    ///    is configured); empty and ciphertext open with the configured
    ///    full-database key. A zero-length file is empty whatever `-journal` lies
    ///    beside it, so admission waits on a writer's lock rather than treating
    ///    its journal as ciphertext. A ciphertext file with no key and
    ///    no row encryption is refused with `backendUnavailable`. Swift reads no
    ///    Keychain; the key comes only from the configuration.
    /// 6. `PRAGMA key` and the cipher check when keyed (the first SQL), then
    ///    `PRAGMA query_only = 1`.
    /// 7. Classifies under a shared lock, through this connection only: one read
    ///    transaction reads the catalog, `page_count` and `journal_mode`, then
    ///    commits. `page_count` 0 is `.empty`; a keyed read is `.ciphertext`; an
    ///    unkeyed read (which SQLite allows only with the plaintext magic) is
    ///    `.plaintext`, `.wal` when `journal_mode` reads `wal` (header bytes 18-19
    ///    are 2) and `.rollback` otherwise. No second descriptor is opened on the
    ///    file, since closing one would drop this process's locks on it. When that
    ///    state disagrees with the one step 5 decided the
    ///    key for, the connection is closed (no checkpoint) and admission restarts
    ///    once from step 2; a second disagreement throws `backendError` "estate at
    ///    <path> changed during admission".
    /// 8. Runs none of `journal_mode = WAL`, synchronous, wal_autocheckpoint,
    ///    journal_size_limit, foreign_keys, mmap_size, the length limit, the
    ///    configured cache_size and temp_store, chmod or Data Protection, and no
    ///    DDL or ledger write. `activate()` runs them.
    ///
    /// Every read works on the returned storage (row, blob and audit reads,
    /// `openExisting(schema:)`, `schemaLedgerVersion(for:)`, `tableExists(_:)`,
    /// `stats(now:)`). Every write, `open(schema:)`, `migrate(to:)`, the bulk-write
    /// and deferred-checkpoint brackets, `checkpointWAL(mode:)`, `performMaintenance` and
    /// `normalizeGeometry()` throw `backendError` until `activate()`.
    ///
    /// Closing an admitted storage that was never activated does not checkpoint:
    /// the main file and any existing `-wal` stay byte-identical. On a WAL estate
    /// with no sidecars, the read creates an empty `-wal` and a `-shm` (S-228 Q1).
    /// A hot `-journal` left by a crashed rollback-mode writer is rolled back into
    /// the main file by the first read; that is SQLite's crash recovery, not a
    /// write by the admission.
    public static func admit(configuration: EstateConfiguration) throws -> SQLiteStorage? {
        let target = try sqliteFileTarget(configuration, operation: "admit")
        for _ in 0..<2 {
            switch try admitOnce(
                configuration: configuration, url: target.url, busyTimeout: target.busyTimeout) {
            case .admitted(let storage): return storage
            case .absent: return nil
            case .changed: continue
            }
        }
        throw StorageError.backendError(underlying: "estate at \(target.url.path) changed during admission")
    }

    /// The SQLite file path and busy timeout of `configuration`. Another backend,
    /// an empty path or `":memory:"` is refused with `invalidConfiguration`: the
    /// admission open is for files.
    private static func sqliteFileTarget(
        _ configuration: EstateConfiguration, operation: String
    ) throws -> (url: URL, busyTimeout: TimeInterval) {
        guard case .sqlite(let url, let busyTimeout) = configuration.backend else {
            throw StorageError.invalidConfiguration(
                reason: "SQLiteStorage.\(operation) needs a .sqlite backend configuration")
        }
        let path = url.path
        guard !path.isEmpty, path != ":memory:", url.lastPathComponent != ":memory:" else {
            throw StorageError.invalidConfiguration(
                reason: "SQLiteStorage.\(operation) needs an estate file path, not \"\(path)\"")
        }
        return (url, busyTimeout)
    }
}
