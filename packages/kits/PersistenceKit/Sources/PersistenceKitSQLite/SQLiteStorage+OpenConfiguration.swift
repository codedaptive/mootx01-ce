// SQLiteStorage+OpenConfiguration.swift
//
// SQLiteStorage's ordinary open: classify the file, then open it writable.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteStorage {
    /// Opens (creating when absent) the estate at the configuration's SQLite path
    /// and runs the whole writable setup: Data Protection, 0600, WAL and the setup
    /// pragmas. The ordinary open; `admit(configuration:)` is the open that writes
    /// nothing until `activate()`.
    public convenience init(configuration: EstateConfiguration) throws {
        guard case .sqlite(let url, let busyTimeout) = configuration.backend else {
            preconditionFailure("SQLiteStorage requires .sqlite backend configuration")
        }
        // The file decides (rulings R-32, R-38), classified into EstateEncryption's
        // states (R-43) by `SQLiteConnection.classifyForOrdinaryOpen(at:)`. It reads
        // a regular file's head through the SQLite handle this storage then keeps,
        // never through a descriptor of its own: closing one would drop every POSIX
        // lock this process holds on the file, a live connection's included.
        // A file with the plaintext header opens plaintext even when a
        // full-database key is configured, and reports the encryption as
        // pending; `mootx01 upgrade` encrypts it with that key. An absent file is
        // new and is created keyed when a key is configured, unless
        // `<url>.pre-encryption` is present: `SQLiteConnection.init` refuses that
        // absent path first, with the R-93 guard's text, before anything is created.
        // An empty file (zero-length, one link, with `-wal` and `-journal` siblings
        // each absent or an empty single-link regular file) is a new database and is
        // keyed when a key is configured, unless `<url>.pre-encryption` is present:
        // the R-93 guard refuses it beside the aside too, in `SQLiteConnection.init`.
        // The ciphertext arm runs three checks on the same file, in this order: a
        // zero-length file with other hard links is refused for R-55; then the R-93
        // guard refuses a zero-length file beside `<url>.pre-encryption` (such a file
        // classes as ciphertext when its `-wal` or `-journal` sibling is not absent or
        // an empty single-link file); then, with no whole-file key and no row
        // encryption configured, a file that is not plaintext is refused here.
        // Any other file opens keyed with the configured key; with none
        // configured it is refused here, naming the state, rather than failing
        // later as an opaque "not a database". The configuration this storage reports is the
        // one it opened with, so a shard keyed from it matches the file. The
        // Swift key comes from the Keychain through the configuration (the
        // caller's), so no key file is read here.
        let (fileState, earlyHandle) = SQLiteConnection.classifyForOrdinaryOpen(at: url)
        let pending: Bool
        let effective: EstateConfiguration
        let keyHex: String?
        do {
            if fileState == .ciphertext {
                try Self.refuseEmptyFileWithOtherLinks(url)
                // The R-93 guard runs here, after R-55 and before the key check, in the
                // order the Rust port uses (R-123). A non-empty file passes at once (one
                // lstat). A zero-length file that classes as ciphertext because a `-wal` or
                // `-journal` sibling holds data, or is not an empty single-link file, is
                // refused beside its `.pre-encryption` aside. A symbolic link passes, so the
                // symlink refusal in `SQLiteConnection` still wins.
                try SQLiteConnection.refusePreEncryptionOrphan(at: url)
                // Only a regular file at the path: a symbolic link also classifies
                // as ciphertext (R-46) and `SQLiteConnection` refuses it with the
                // symlink error.
                if try configuration.encryptionConfig.fullDatabaseKeyHex == nil
                    && !configuration.encryptionConfig.usesRowCrypto
                    && Self.isRegularFile(url) {
                    throw StorageError.backendUnavailable(
                        reason: "estate at \(url.path) is not a plaintext SQLite file (encrypted, or not a database) "
                            + "and no whole-file key was given; open it with its key from the Keychain "
                            + "(KeychainKeyStore.loadKey()).")
                }
            }
            pending = try configuration.encryptionConfig.fullDatabaseKeyHex != nil && fileState == .plaintext
            effective = pending ? configuration.replacingEncryption(.plaintext) : configuration
            // FullDatabase (Mode 3): the SQLCipher key (hex) is applied at open via
            // PRAGMA key. nil for plaintext / row-encryption — a normal SQLite file.
            keyHex = try effective.encryptionConfig.fullDatabaseKeyHex
        } catch {
            // A refused open closes the classification handle with no SQL run on it:
            // the pager has not opened a `-wal` (that happens on the first read), so
            // the close cannot checkpoint or delete one, and the unix VFS holds the
            // descriptor open while another connection holds a lock on the file.
            if let earlyHandle { sqlite3_close(earlyHandle) }
            throw error
        }
        let conn = try SQLiteConnection(
            url: url,
            busyTimeout: busyTimeout,
            keyHex: keyHex,
            cacheSize: configuration.sqliteCacheSize,
            tempStore: configuration.sqliteTempStore,
            openedHandle: earlyHandle,
            synchronous: configuration.sqliteSynchronous
        )
        self.init(
            openedConfiguration: effective, encryptionPending: pending, connection: conn,
            admittedFileState: nil, openPhase: .ordinary)
    }
}
