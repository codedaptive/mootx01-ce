// SQLiteConnection+EstateFileState.swift
//
// The ordinary open's estate file classification, read through the SQLite
// handle that becomes the storage's connection.

import Foundation
import EstateEncryption
import PersistenceKit
import SQLCipher

extension SQLiteConnection {
    static func classifyForOrdinaryOpen(
        at url: URL
    ) -> (state: EstateEncryptionMigrator.EstateFileState, handle: OpaquePointer?) {
        var info = stat()
        guard lstat(url.path, &info) == 0 else { return (errno == ENOENT ? .absent : .ciphertext, nil) }
        switch info.st_mode & S_IFMT {
        case S_IFDIR: return (.absent, nil)
        case S_IFREG: break
        default: return (.ciphertext, nil)
        }
        let flags = SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE | SQLITE_OPEN_FULLMUTEX
        let handle: OpaquePointer
        do {
            // nil only with `nilWhenVanished`, which this open does not ask for.
            guard let opened = try openHandle(
                path: url.path, flags: flags, failurePrefix: "sqlite open", fallbackMessage: "open failed")
            else { return (stateAfterFailedOpen(url), nil) }
            handle = opened
        } catch StorageError.sqliteInitializeFailed {
            return (EstateEncryptionMigrator.detectEstateFileState(at: url), nil)
        } catch {
            return (stateAfterFailedOpen(url), nil)
        }
        guard let (size, head) = mainFileHead(of: handle) else { return (.ciphertext, handle) }
        if size >= Int64(EstateEncryptionMigrator.plaintextSQLiteMagic.count) {
            return (head == EstateEncryptionMigrator.plaintextSQLiteMagic ? .plaintext : .ciphertext, handle)
        }
        guard size == 0 else { return (.ciphertext, handle) }
        let emptyMain = info.st_size == 0 && info.st_nlink == 1
        return (emptyMain && siblingsHoldNothing(url) ? .empty : .ciphertext, handle)
    }

    /// The class of `url` after its open failed: `.absent` when `lstat` now fails
    /// with `ENOENT`, `.ciphertext` otherwise.
    private static func stateAfterFailedOpen(_ url: URL) -> EstateEncryptionMigrator.EstateFileState {
        var info = stat()
        return lstat(url.path, &info) != 0 && errno == ENOENT ? .absent : .ciphertext
    }

    /// Whether `<url>-wal` and `<url>-journal` are each absent (`lstat` fails with
    /// `ENOENT`) or a zero-length regular file with one link, by `lstat`: SQLite reads
    /// both siblings when it opens the file, so a zero-length estate beside one that
    /// holds anything is not a new database (EstateEncryption's sibling rule, C-3).
    private static func siblingsHoldNothing(_ url: URL) -> Bool {
        ["-wal", "-journal"].allSatisfy { suffix in
            var info = stat()
            if lstat(url.path + suffix, &info) != 0 { return errno == ENOENT }
            return SQLiteStorage.isEmptySingleLinkRegularFile(url.path + suffix)
        }
    }
}
