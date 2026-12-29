// SQLiteStorage+FileChecks.swift
//
// SQLiteStorage's lstat checks on the estate path before an open.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteStorage {
    /// True when the path itself (lstat, not following a link) is a regular file.
    static func isRegularFile(_ url: URL) -> Bool {
        var info = stat()
        return lstat(url.path, &info) == 0 && (info.st_mode & S_IFMT) == S_IFREG
    }

    /// Refuse a zero-length regular file with more than one hard link (ruling
    /// R-55, EstateEncryption Caller duty 9). `detectEstateFileState` reports
    /// it as `ciphertext` and carries no reason, so the wording is the
    /// opener's: SQLite would otherwise create the estate (keyed, when a key
    /// is configured) in an inode another path also reaches. A symbolic link
    /// at the path is refused by `SQLiteConnection` and is never
    /// `empty` (R-46). Throws `StorageError.backendUnavailable(reason:)`
    /// naming the path.
    static func refuseEmptyFileWithOtherLinks(_ url: URL) throws {
        var info = stat()
        guard lstat(url.path, &info) == 0 else { return }
        let isRegular = (info.st_mode & S_IFMT) == S_IFREG
        guard isRegular, info.st_size == 0, info.st_nlink > 1 else { return }
        throw StorageError.backendUnavailable(
            reason: "estate at \(url.path) is an empty file that has other links (\(info.st_nlink) names reach it); "
                + "refusing to create an estate in it, because the key would be written into a file another "
                + "path also reaches. Remove the other links, or the file, and open again.")
    }
}
