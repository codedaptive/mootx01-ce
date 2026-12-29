// SQLiteStorage+AdmitOnce.swift
//
// One pass of the admission open, steps 2-7 of `admit(configuration:)`.

import Foundation
import EstateEncryption
import PersistenceKit

extension SQLiteStorage {

    /// One admission attempt's outcome.
    enum AdmissionAttempt {
        case admitted(SQLiteStorage)
        /// Nothing at the path.
        case absent
        /// The state under the lock disagreed with the state the key was decided for.
        case changed
    }

    /// Steps 2-7 of `admit(configuration:)`, once.
    static func admitOnce(
        configuration: EstateConfiguration, url: URL, busyTimeout: TimeInterval
    ) throws -> AdmissionAttempt {
        try refuseBeforeOpening(url, configuration: configuration, operation: "admit")
        guard try pathEntryExists(url) else { return .absent }
        // A directory at the path is no estate, as for the ordinary open's
        // classifier; it is never opened.
        if isDirectory(url) { return .absent }
        // Before the open, by `lstat`: a zero-length main file beside a `-wal`
        // that is not empty is never read (`refuseZeroLengthMainBesideWALWithData`).
        try refuseZeroLengthMainBesideWALWithData(url)

        // The connection opens before the key decision, so the file is classified
        // for it through this connection's own descriptor (`fileStateThrough`),
        // never through a descriptor of the admission's own: closing one would
        // release every POSIX lock this process holds on the file, another
        // connection's exclusive lock included. The open creates
        // nothing and runs no SQL, so `PRAGMA key` stays the first statement.
        guard let connection = try SQLiteConnection(
            existingFileAt: url, busyTimeout: busyTimeout,
            cacheSize: configuration.sqliteCacheSize, tempStore: configuration.sqliteTempStore,
            synchronous: configuration.sqliteSynchronous)
        else { return .absent }
        let before = fileStateThrough(connection, url: url)
        if before == .absent {
            connection.close()
            return .absent
        }

        let configuredKeyHex: String?
        do {
            // Test seam (DEBUG builds only): `SQLiteOpenStepSeams` is not compiled in Release.
            #if DEBUG
            SQLiteOpenStepSeams.shared.run(.admissionBeforeFirstSQL, estate: url, with: url)
            #endif
            // Again just before the first SQL (`applyExistingFileKey` below): a
            // `-wal` written since the check before the open must still stop the
            // read that would delete it.
            try refuseZeroLengthMainBesideWALWithData(url)
            configuredKeyHex = try configuration.encryptionConfig.fullDatabaseKeyHex
            if before == .ciphertext && configuredKeyHex == nil
                && !configuration.encryptionConfig.usesRowCrypto && isRegularFile(url) {
                throw StorageError.backendUnavailable(
                    reason: "estate at \(url.path) is not a plaintext SQLite file (encrypted, or not a database) "
                        + "and no whole-file key was given; open it with its key from the Keychain "
                        + "(KeychainKeyStore.loadKey()).")
            }
        } catch {
            connection.close()
            throw error
        }
        // The ordinary open's key decision: a plaintext file opens without a key.
        let keyHex = before == .plaintext ? nil : configuredKeyHex

        let found: SQLiteEstateFileState
        do {
            try connection.applyExistingFileKey(keyHex: keyHex)
            try connection.exec("PRAGMA query_only = 1;")
            found = try classifyUnderSharedLock(connection, keyed: keyHex != nil)
        } catch {
            // A read through the wrong key fails (a keyed connection on a file that
            // became plaintext); the file's state now tells a change from a fault.
            // Classified again through this connection's descriptor, before it closes.
            let now = fileStateThrough(connection, url: url)
            connection.close()
            if now != before { return .changed }
            throw error
        }
        guard coarseState(found) == before else {
            connection.close()
            return .changed
        }

        let pending = configuredKeyHex != nil && before == .plaintext
        let opened = pending ? configuration.replacingEncryption(.plaintext) : configuration
        return .admitted(SQLiteStorage(
            openedConfiguration: opened, encryptionPending: pending, connection: connection,
            admittedFileState: found, openPhase: .admitted))
    }

    /// The read-only guards admission runs on the real path before anything else,
    /// in the ordinary open's order: the key literal check (`invalidConfiguration`),
    /// the symlink refusal (I-29), R-55 and the R-93 pre-encryption orphan guard.
    private static func refuseBeforeOpening(
        _ url: URL, configuration: EstateConfiguration, operation: String
    ) throws {
        _ = try SQLCipherRawKey.literal(forKeyHex: try configuration.encryptionConfig.fullDatabaseKeyHex)
        try SQLiteConnection.refuseSymlink(at: url, operation: operation)
        try refuseEmptyFileWithOtherLinks(url)
        try SQLiteConnection.refusePreEncryptionOrphan(at: url)
    }

    /// Whether anything is at `url` (`lstat`, links not followed). `ENOENT` and
    /// `ENOTDIR` (a parent component that is absent or not a directory) are
    /// "nothing"; any other failure throws `backendError` naming the errno.
    private static func pathEntryExists(_ url: URL) throws -> Bool {
        var info = stat()
        if lstat(url.path, &info) == 0 { return true }
        let err = errno
        if err == ENOENT || err == ENOTDIR { return false }
        throw StorageError.backendError(
            underlying: "cannot inspect \(url.path): \(String(cString: strerror(err))) (errno \(err))")
    }

    /// Whether the entry at `url` is a directory, from `lstat` (links not followed).
    private static func isDirectory(_ url: URL) -> Bool {
        var info = stat()
        return lstat(url.path, &info) == 0 && (info.st_mode & S_IFMT) == S_IFDIR
    }

    /// The EstateEncryption state an admission state corresponds to, for the
    /// disagreement check (the journal format does not decide the key).
    private static func coarseState(_ state: SQLiteEstateFileState) -> EstateEncryptionMigrator.EstateFileState {
        switch state {
        case .empty: return .empty
        case .plaintext: return .plaintext
        case .ciphertext: return .ciphertext
        }
    }
}
